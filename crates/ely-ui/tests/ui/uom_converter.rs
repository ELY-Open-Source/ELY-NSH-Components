//! 0757 UomConverter: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{uom_converter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(uom_converter().units(vec!["EACH".into(), "CASE".into()]).sizes(vec![1.0, 12.0])))
}

#[test]
fn uom_converter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Converted quantity 12.00 EACH").unwrap(), "missing {}; on screen: {:?}", "label:Converted quantity 12.00 EACH", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UC_CHECKED".into(), "QV0S0 {item}".into()), ("UC_FROM".into(), "QV1S0".into()), ("UC_PICK".into(), "QV2S0".into()), ("UC_QTY".into(), "QV3S0".into()), ("UC_RESULT".into(), "QV4S0".into()), ("UC_SIZE".into(), "QV5S0 {n}".into()), ("UC_SIZES".into(), "QV6S0".into()), ("UC_TITLE".into(), "QV7S0".into()), ("UC_TO".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(uom_converter().units(vec!["EACH".into(), "CASE".into()]).sizes(vec![1.0, 12.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(uom_converter().units(vec!["EACH".into(), "CASE".into()]).sizes(vec![1.0, 12.0])))
}

#[test]
fn uom_converter_overrides_copy() {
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
