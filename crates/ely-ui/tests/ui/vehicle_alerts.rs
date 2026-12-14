//! 1728 VehicleAlerts: generated from compose; renders and answers its checks.

use ely_nsh_car::{vehicle_alerts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_alerts().variant(ely_nsh_car::VehicleAlertsVariant::Inline).items(vec![vec!["Tyre low".into(), "Rear left".into(), "08:10".into()]]))))
}

#[test]
fn vehicle_alerts_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/tyre low/i").unwrap(), "missing {}; on screen: {:?}", "text:/tyre low/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VA_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("VA_EMPTY".into(), "QV1S0".into()), ("VA_LABEL".into(), "QV2S0".into()), ("VA_OPEN".into(), "QV3S0 {n}".into()), ("VA_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_alerts().variant(ely_nsh_car::VehicleAlertsVariant::Inline).items(vec![vec!["Tyre low".into(), "Rear left".into(), "08:10".into()]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_alerts().variant(ely_nsh_car::VehicleAlertsVariant::Inline).items(vec![vec!["Tyre low".into(), "Rear left".into(), "08:10".into()]]))))
}

#[test]
fn vehicle_alerts_overrides_copy() {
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
