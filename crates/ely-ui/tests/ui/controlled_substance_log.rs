//! 0907 ControlledSubstanceLog: generated from compose; renders and answers its checks.

use ely_nsh_medical::{controlled_substance_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(controlled_substance_log().drug("MORPHINE 10 MG").balance(24.0).on_count(move || said.set("count".into()))))
}

#[test]
fn controlled_substance_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:On-hand balance 24 tablets").unwrap(), "missing {}; on screen: {:?}", "label:On-hand balance 24 tablets", app.screen().texts());
    app.press("text:LOG COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count").unwrap(), "missing {}; on screen: {:?}", "text:said:count", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_BALANCE".into(), "QV0S0".into()), ("CS_COUNT".into(), "QV1S0".into()), ("CS_LOG".into(), "QV2S0".into()), ("CS_UNITS".into(), "QV3S0".into()), ("CS_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(controlled_substance_log().drug("MORPHINE 10 MG").balance(24.0).on_count(move || said.set("count".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(controlled_substance_log().drug("MORPHINE 10 MG").balance(24.0).on_count(move || said.set("count".into()))))
}

#[test]
fn controlled_substance_log_overrides_copy() {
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
