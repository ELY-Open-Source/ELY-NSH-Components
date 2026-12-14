//! 1154 AccountTimeline: generated from compose; renders and answers its checks.

use ely_nsh_saas::{account_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(account_timeline().kinds(vec!["Billing".into(), "Support".into()]).events(vec!["Upgraded".into(), "Ticket opened".into()]).times(vec!["2 Dec".into(), "1 Dec".into()]).members(vec![0, 1]).on_select(move |i: &u32| said.set(format!("ev {i}").into())))))
}

#[test]
fn account_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BILLING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/upgraded/i").unwrap(), "still shows {}; on screen: {:?}", "text:/upgraded/i", app.screen().texts());
    app.press("text:/ticket opened/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ev 1").unwrap(), "missing {}; on screen: {:?}", "text:said:ev 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_COUNTS".into(), "QV0S0".into()), ("AT_KINDS".into(), "QV1S0".into()), ("AT_LABEL".into(), "QV2S0".into()), ("AT_NOW".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(account_timeline().kinds(vec!["Billing".into(), "Support".into()]).events(vec!["Upgraded".into(), "Ticket opened".into()]).times(vec!["2 Dec".into(), "1 Dec".into()]).members(vec![0, 1]).on_select(move |i: &u32| said.set(format!("ev {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(account_timeline().kinds(vec!["Billing".into(), "Support".into()]).events(vec!["Upgraded".into(), "Ticket opened".into()]).times(vec!["2 Dec".into(), "1 Dec".into()]).members(vec![0, 1]).on_select(move |i: &u32| said.set(format!("ev {i}").into())))))
}

#[test]
fn account_timeline_overrides_copy() {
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
