//! 0793 ShiftStartCheck: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{shift_start_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_start_check().items(vec!["SCANNER CHARGED".into(), "LICENCE ON ME".into()])))
}

#[test]
fn shift_start_check_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SCANNER CHARGED").unwrap(), "missing {}; on screen: {:?}", "text:SCANNER CHARGED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SH_ALL".into(), "QV0S0".into()), ("SH_FIT".into(), "QV1S0".into()), ("SH_FIT_HINT".into(), "QV2S0".into()), ("SH_MIXED".into(), "QV3S0".into()), ("SH_NO".into(), "QV4S0".into()), ("SH_START".into(), "QV5S0".into()), ("SH_TITLE".into(), "QV6S0".into()), ("SH_YES".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_start_check().items(vec!["SCANNER CHARGED".into(), "LICENCE ON ME".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_start_check().items(vec!["SCANNER CHARGED".into(), "LICENCE ON ME".into()])))
}

#[test]
fn shift_start_check_overrides_copy() {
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
