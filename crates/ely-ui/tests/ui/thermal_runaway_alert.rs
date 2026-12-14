//! 2345 ThermalRunawayAlert: generated from compose; renders and answers its checks.

use ely_nsh_energy::{thermal_runaway_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermal_runaway_alert().rack("Rack 4").breached(true).details(vec!["71.2 °C".into()]))))
}

#[test]
fn thermal_runaway_alert_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Rack 4/").unwrap(), "missing {}; on screen: {:?}", "text:/Rack 4/", app.screen().texts());
    assert!(app.screen().matches("text:71.2 °C").unwrap(), "missing {}; on screen: {:?}", "text:71.2 °C", app.screen().texts());
    assert!(app.screen().matches("label:/Thermal threshold Breached/i").unwrap(), "missing {}; on screen: {:?}", "label:/Thermal threshold Breached/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_BELOW".into(), "QV0S0".into()), ("TR_ISOLATE".into(), "QV1S0".into()), ("TR_MESSAGE".into(), "QV2S0 {rack}".into()), ("TR_PAST".into(), "QV3S0".into()), ("TR_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("TR_THRESHOLD".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermal_runaway_alert().rack("Rack 4").breached(true).details(vec!["71.2 °C".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermal_runaway_alert().rack("Rack 4").breached(true).details(vec!["71.2 °C".into()]))))
}

#[test]
fn thermal_runaway_alert_overrides_copy() {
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
