//! 2375 SmartMeterCard: generated from compose; renders and answers its checks.

use ely_nsh_energy::{smart_meter_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_meter_card().meter("SM-0048211").reading("12840.6").connected(false))))
}

#[test]
fn smart_meter_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Telemetry link Offline/i").unwrap(), "missing {}; on screen: {:?}", "label:/Telemetry link Offline/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_BARS".into(), "QV0S0 | QV0S1 {bars} {total}".into()), ("SM_KWH".into(), "QV1S0".into()), ("SM_LINK".into(), "QV2S0".into()), ("SM_OFFLINE".into(), "QV3S0".into()), ("SM_ONLINE".into(), "QV4S0".into()), ("SM_READING".into(), "QV5S0".into()), ("SM_SIGNAL".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_meter_card().meter("SM-0048211").reading("12840.6").connected(false))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_meter_card().meter("SM-0048211").reading("12840.6").connected(false))))
}

#[test]
fn smart_meter_card_overrides_copy() {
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
