//! 1107 CancelSubscriptionFlow: generated from compose; renders and answers its checks.

use ely_nsh_saas::{cancel_subscription_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(cancel_subscription_flow().reasons(vec!["Too expensive".into()]).offer("Half price for 3 months").ends("1 Jan").on_stay(move || said.set("stay".into())))))
}

#[test]
fn cancel_subscription_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:KEEP PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stay").unwrap(), "missing {}; on screen: {:?}", "text:said:stay", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_BACK".into(), "QV0S0".into()), ("CS_ENDS".into(), "QV1S0 {date}".into()), ("CS_FINISH".into(), "QV2S0".into()), ("CS_HOLD".into(), "QV3S0".into()), ("CS_NEXT".into(), "QV4S0".into()), ("CS_NOTE".into(), "QV5S0".into()), ("CS_NOTE_HINT".into(), "QV6S0".into()), ("CS_OFFER".into(), "QV7S0".into()), ("CS_STAY".into(), "QV8S0".into()), ("CS_STEP".into(), "QV9S0 {n} {total} {name}".into()), ("CS_STEPS".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("CS_WHY".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(cancel_subscription_flow().reasons(vec!["Too expensive".into()]).offer("Half price for 3 months").ends("1 Jan").on_stay(move || said.set("stay".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(cancel_subscription_flow().reasons(vec!["Too expensive".into()]).offer("Half price for 3 months").ends("1 Jan").on_stay(move || said.set("stay".into())))))
}

#[test]
fn cancel_subscription_flow_overrides_copy() {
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
