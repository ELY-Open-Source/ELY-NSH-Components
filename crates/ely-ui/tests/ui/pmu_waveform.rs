//! 2313 PmuWaveform: generated from compose; renders and answers its checks.

use ely_nsh_energy::{pmu_waveform};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pmu_waveform().samples(vec![0.0, 1.0, 0.0, -1.0]).readings(vec!["V 231.4 kV".into(), "A -12.6 DEG".into()]))))
}

#[test]
fn pmu_waveform_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/231.4/").unwrap(), "missing {}; on screen: {:?}", "label:/231.4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PW_BACKLIGHT".into(), "QV0S0".into()), ("PW_READOUT".into(), "QV1S0".into()), ("PW_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pmu_waveform().samples(vec![0.0, 1.0, 0.0, -1.0]).readings(vec!["V 231.4 kV".into(), "A -12.6 DEG".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pmu_waveform().samples(vec![0.0, 1.0, 0.0, -1.0]).readings(vec!["V 231.4 kV".into(), "A -12.6 DEG".into()]))))
}

#[test]
fn pmu_waveform_overrides_copy() {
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
