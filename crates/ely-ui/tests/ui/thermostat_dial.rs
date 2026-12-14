//! 1505 ThermostatDial: generated from compose; renders and answers its checks.

use ely_nsh_home::{thermostat_dial};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermostat_dial().target(21.0).current("19.5").mode(0))))
}

#[test]
fn thermostat_dial_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/19.5/").unwrap(), "missing {}; on screen: {:?}", "label:/19.5/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TH_MODE".into(), "QV0S0".into()), ("TH_MODES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("TH_MODE_WORDS".into(), "QV2S0 | QV2S1 {mode}".into()), ("TH_NOW".into(), "QV3S0".into()), ("TH_TARGET".into(), "QV4S0".into()), ("TH_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermostat_dial().target(21.0).current("19.5").mode(0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermostat_dial().target(21.0).current("19.5").mode(0))))
}

#[test]
fn thermostat_dial_overrides_copy() {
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
