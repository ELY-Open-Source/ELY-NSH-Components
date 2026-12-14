//! 1143 FeedbackWidget: generated from compose; renders and answers its checks.

use ely_nsh_saas::{feedback_widget};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feedback_widget().topics(vec!["Billing".into()]).on_send(move |e: &ely_nsh_saas::FeedbackWidgetEvent| { let ely_nsh_saas::FeedbackWidgetEvent::Send(s, _, _, _) = e; said.set(format!("score {s}").into()) }))))
}

#[test]
fn feedback_widget_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/(^|[^0-9])4([^0-9]|$)/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND FEEDBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:score 4").unwrap(), "missing {}; on screen: {:?}", "text:said:score 4", app.screen().texts());
    assert!(app.screen().matches("text:FEEDBACK RECEIVED").unwrap(), "missing {}; on screen: {:?}", "text:FEEDBACK RECEIVED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FB_CONTACT".into(), "QV0S0".into()), ("FB_FORMAT".into(), "QV1S0 {n} {total}".into()), ("FB_NOTE".into(), "QV2S0".into()), ("FB_NOTE_HINT".into(), "QV3S0".into()), ("FB_SCORE".into(), "QV4S0".into()), ("FB_SEND".into(), "QV5S0".into()), ("FB_STEP".into(), "QV6S0 {n} {total}".into()), ("FB_THANKS".into(), "QV7S0".into()), ("FB_THANKS_BODY".into(), "QV8S0".into()), ("FB_TITLE".into(), "QV9S0".into()), ("FB_TOPIC".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feedback_widget().topics(vec!["Billing".into()]).on_send(move |e: &ely_nsh_saas::FeedbackWidgetEvent| { let ely_nsh_saas::FeedbackWidgetEvent::Send(s, _, _, _) = e; said.set(format!("score {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feedback_widget().topics(vec!["Billing".into()]).on_send(move |e: &ely_nsh_saas::FeedbackWidgetEvent| { let ely_nsh_saas::FeedbackWidgetEvent::Send(s, _, _, _) = e; said.set(format!("score {s}").into()) }))))
}

#[test]
fn feedback_widget_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
