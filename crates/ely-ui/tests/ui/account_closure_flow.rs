//! 0474 AccountClosureFlow: generated from compose; renders and answers its checks.

use ely_nsh_finance::{account_closure_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_flow().destinations(vec!["ANOTHER BROKER".into()])))
}

#[test]
fn account_closure_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ANOTHER BROKER").unwrap(), "missing {}; on screen: {:?}", "text:ANOTHER BROKER", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AC_BACK".into(), "QV0S0".into()), ("AC_DESTINATION".into(), "QV1S0".into()), ("AC_DONE".into(), "QV2S0".into()), ("AC_FINAL".into(), "QV3S0".into()), ("AC_FINAL_BODY".into(), "QV4S0".into()), ("AC_HOLD".into(), "QV5S0".into()), ("AC_NEXT".into(), "QV6S0".into()), ("AC_REASON".into(), "QV7S0".into()), ("AC_REASONS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4".into()), ("AC_STEP".into(), "QV9S0 {n} {total} {name}".into()), ("AC_STEPS".into(), "QV10S0 | QV10S1 | QV10S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_flow().destinations(vec!["ANOTHER BROKER".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_flow().destinations(vec!["ANOTHER BROKER".into()])))
}

#[test]
fn account_closure_flow_overrides_copy() {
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
