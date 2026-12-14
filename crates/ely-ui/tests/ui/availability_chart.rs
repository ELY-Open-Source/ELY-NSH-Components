//! 2330 AvailabilityChart: generated from compose; renders and answers its checks.

use ely_nsh_energy::{availability_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(availability_chart().availability(0.974).days(vec!["Mon".into()]).hours(vec![vec![22.0], vec![1.5], vec![0.5]]))))
}

#[test]
fn availability_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Monthly availability/i").unwrap(), "missing {}; on screen: {:?}", "label:/Monthly availability/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AV_HOURS".into(), "QV0S0".into()), ("AV_MONTH".into(), "QV1S0".into()), ("AV_READOUT".into(), "QV2S0 {value}".into()), ("AV_SERIES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("AV_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(availability_chart().availability(0.974).days(vec!["Mon".into()]).hours(vec![vec![22.0], vec![1.5], vec![0.5]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(availability_chart().availability(0.974).days(vec!["Mon".into()]).hours(vec![vec![22.0], vec![1.5], vec![0.5]]))))
}

#[test]
fn availability_chart_overrides_copy() {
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
