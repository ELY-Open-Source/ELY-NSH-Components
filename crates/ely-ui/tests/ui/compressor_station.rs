//! 2403 CompressorStation: generated from compose; renders and answers its checks.

use ely_nsh_energy::{compressor_station};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_station().readings(vec!["48.2 bar".into()]).units(vec!["C-1".into()]).states(vec![0]))))
}

#[test]
fn compressor_station_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^48.2 bar$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^48.2 bar$/i", app.screen().texts());
    assert!(app.screen().matches("label:/C-1/i").unwrap(), "missing {}; on screen: {:?}", "label:/C-1/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ITEMS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CO_READINGS".into(), "QV1S0".into()), ("CO_STATES".into(), "QV2S0 | QV2S1 | QV2S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_station().readings(vec!["48.2 bar".into()]).units(vec!["C-1".into()]).states(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_station().readings(vec!["48.2 bar".into()]).units(vec!["C-1".into()]).states(vec![0]))))
}

#[test]
fn compressor_station_overrides_copy() {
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
