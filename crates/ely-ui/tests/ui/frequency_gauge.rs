//! 2303 FrequencyGauge: generated from compose; renders and answers its checks.

use ely_nsh_energy::{frequency_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(frequency_gauge().hz(49.8).nominal(50.0))))
}

#[test]
fn frequency_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Nominal band Out of band/i").unwrap(), "missing {}; on screen: {:?}", "label:/Nominal band Out of band/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FG_BAND".into(), "QV0S0".into()), ("FG_HZ".into(), "QV1S0".into()), ("FG_IN".into(), "QV2S0".into()), ("FG_LABELS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("FG_OUT".into(), "QV4S0".into()), ("FG_READOUT".into(), "QV5S0".into()), ("FG_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(frequency_gauge().hz(49.8).nominal(50.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(frequency_gauge().hz(49.8).nominal(50.0))))
}

#[test]
fn frequency_gauge_overrides_copy() {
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
