//! 0718 PackageDimensionsInput: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{package_dimensions_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(package_dimensions_input().value(vec![40.0, 30.0, 20.0, 5.0])))
}

#[test]
fn package_dimensions_input_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Dimensional weight 4.8 kg").unwrap(), "missing {}; on screen: {:?}", "label:Dimensional weight 4.8 kg", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PX_DIM".into(), "QV0S0".into()), ("PX_SIDES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PX_TITLE".into(), "QV2S0".into()), ("PX_UNIT".into(), "QV3S0".into()), ("PX_UNITS".into(), "QV4S0 | QV4S1".into()), ("PX_WEIGHT".into(), "QV5S0".into()), ("PX_WEIGHT_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(package_dimensions_input().value(vec![40.0, 30.0, 20.0, 5.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(package_dimensions_input().value(vec![40.0, 30.0, 20.0, 5.0])))
}

#[test]
fn package_dimensions_input_overrides_copy() {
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
