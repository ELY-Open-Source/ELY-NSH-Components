//! 2343 ChargeDischargePlan: generated from compose; renders and answers its checks.

use ely_nsh_energy::{charge_discharge_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_discharge_plan().hours(vec!["02:00".into()]).power(vec![-1200.0]))))
}

#[test]
fn charge_discharge_plan_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-1200").unwrap(), "missing {}; on screen: {:?}", "text:-1200", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_COLUMNS".into(), "QV0S0 | QV0S1".into()), ("CP_EDIT".into(), "QV1S0 {cell}".into()), ("CP_INVALID".into(), "QV2S0".into()), ("CP_KW".into(), "QV3S0".into()), ("CP_SERIES".into(), "QV4S0".into()), ("CP_TABLE".into(), "QV5S0".into()), ("CP_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_discharge_plan().hours(vec!["02:00".into()]).power(vec![-1200.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_discharge_plan().hours(vec!["02:00".into()]).power(vec![-1200.0]))))
}

#[test]
fn charge_discharge_plan_overrides_copy() {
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
