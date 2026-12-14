//! 1633 EnergyConsumption: generated from compose; renders and answers its checks.

use ely_nsh_car::{energy_consumption};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_consumption().values(vec![15.0, 18.0]).ticks(vec!["0".into(), "5".into()]))))
}

#[test]
fn energy_consumption_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AVERAGE").unwrap(), "missing {}; on screen: {:?}", "text:AVERAGE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_ITEMS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("EC_LABEL".into(), "QV1S0".into()), ("EC_SERIES".into(), "QV2S0".into()), ("EC_TITLE".into(), "QV3S0".into()), ("EC_UNIT".into(), "QV4S0".into()), ("EC_VALUE".into(), "QV5S0 {u}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_consumption().values(vec![15.0, 18.0]).ticks(vec!["0".into(), "5".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_consumption().values(vec![15.0, 18.0]).ticks(vec!["0".into(), "5".into()]))))
}

#[test]
fn energy_consumption_overrides_copy() {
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
