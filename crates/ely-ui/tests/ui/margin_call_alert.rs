//! 0440 MarginCallAlert: generated from compose; renders and answers its checks.

use ely_nsh_finance::{margin_call_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_call_alert().terms(vec!["$40,000".into(), "$12,000".into(), "$28,000".into()]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn margin_call_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$28,000").unwrap(), "missing {}; on screen: {:?}", "text:$28,000", app.screen().texts());
    app.press("text:DEPOSIT FUNDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deposit").unwrap(), "missing {}; on screen: {:?}", "text:said:deposit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_BODY".into(), "QV0S0".into()), ("MC_DEPOSIT".into(), "QV1S0".into()), ("MC_DUE".into(), "QV2S0".into()), ("MC_OVERDUE".into(), "QV3S0".into()), ("MC_REDUCE".into(), "QV4S0".into()), ("MC_TERMS".into(), "QV5S0".into()), ("MC_TERM_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("MC_TITLE".into(), "QV7S0".into()), ("MC_UNITS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_call_alert().terms(vec!["$40,000".into(), "$12,000".into(), "$28,000".into()]).on_deposit(move || said.set("deposit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_call_alert().terms(vec!["$40,000".into(), "$12,000".into(), "$28,000".into()]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn margin_call_alert_overrides_copy() {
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
