//! 2287 EnergyPerUnit: generated from compose; renders and answers its checks.

use ely_nsh_industry::{energy_per_unit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_per_unit().value("1.84 kWh").delta("-3.1%").trend(vec![1.9, 1.84]).lines(vec!["L-1".into()]).values(vec![vec![1.9], vec![1.84]]))))
}

#[test]
fn energy_per_unit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.84 kWh").unwrap(), "missing {}; on screen: {:?}", "text:1.84 kWh", app.screen().texts());
    assert!(app.screen().matches("text:/-3\\.1%/").unwrap(), "missing {}; on screen: {:?}", "text:/-3\\.1%/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EU_DOWN".into(), "QV0S0 {delta}".into()), ("EU_LINES".into(), "QV1S0".into()), ("EU_PERIOD".into(), "QV2S0".into()), ("EU_SERIES".into(), "QV3S0 | QV3S1".into()), ("EU_TITLE".into(), "QV4S0".into()), ("EU_UNIT".into(), "QV5S0".into()), ("EU_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_per_unit().value("1.84 kWh").delta("-3.1%").trend(vec![1.9, 1.84]).lines(vec!["L-1".into()]).values(vec![vec![1.9], vec![1.84]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_per_unit().value("1.84 kWh").delta("-3.1%").trend(vec![1.9, 1.84]).lines(vec!["L-1".into()]).values(vec![vec![1.9], vec![1.84]]))))
}

#[test]
fn energy_per_unit_overrides_copy() {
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
