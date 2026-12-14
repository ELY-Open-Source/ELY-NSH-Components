//! 2327 PowerCurve: generated from compose; renders and answers its checks.

use ely_nsh_energy::{power_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_curve().speeds(vec![4.0, 8.0]).warranted(vec![120.0, 1450.0]).measured(vec![vec![8.1, 1390.0]]).deviation("-3.1%"))))
}

#[test]
fn power_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-3.1%").unwrap(), "missing {}; on screen: {:?}", "text:-3.1%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC_ITEMS".into(), "QV0S0".into()), ("PC_SERIES".into(), "QV1S0 | QV1S1".into()), ("PC_SUMMARY".into(), "QV2S0".into()), ("PC_TITLE".into(), "QV3S0".into()), ("PC_UNITS".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_curve().speeds(vec![4.0, 8.0]).warranted(vec![120.0, 1450.0]).measured(vec![vec![8.1, 1390.0]]).deviation("-3.1%"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_curve().speeds(vec![4.0, 8.0]).warranted(vec![120.0, 1450.0]).measured(vec![vec![8.1, 1390.0]]).deviation("-3.1%"))))
}

#[test]
fn power_curve_overrides_copy() {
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
