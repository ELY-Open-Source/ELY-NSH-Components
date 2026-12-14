//! 2338 CellVoltageMap: generated from compose; renders and answers its checks.

use ely_nsh_energy::{cell_voltage_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cell_voltage_map().modules(vec!["M1".into()]).cells(vec!["1".into(), "2".into()]).volts(vec![vec![3.312, 3.296]]))))
}

#[test]
fn cell_voltage_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.312").unwrap(), "missing {}; on screen: {:?}", "text:3.312", app.screen().texts());
    assert!(app.screen().matches("text:3.296").unwrap(), "missing {}; on screen: {:?}", "text:3.296", app.screen().texts());
    assert!(app.screen().matches("text:16").unwrap(), "missing {}; on screen: {:?}", "text:16", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CV_LEGEND".into(), "QV0S0 | QV0S1".into()), ("CV_SPREAD".into(), "QV1S0".into()), ("CV_TERMS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CV_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cell_voltage_map().modules(vec!["M1".into()]).cells(vec!["1".into(), "2".into()]).volts(vec![vec![3.312, 3.296]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cell_voltage_map().modules(vec!["M1".into()]).cells(vec!["1".into(), "2".into()]).volts(vec![vec![3.312, 3.296]]))))
}

#[test]
fn cell_voltage_map_overrides_copy() {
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
