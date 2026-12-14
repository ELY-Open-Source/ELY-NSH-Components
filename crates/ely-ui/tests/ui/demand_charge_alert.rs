//! 2384 DemandChargeAlert: generated from compose; renders and answers its checks.

use ely_nsh_energy::{demand_charge_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_charge_alert().time("14:05").demand(92.0).peak(96.0).on_shed(move || said.set("shed".into())))))
}

#[test]
fn demand_charge_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHED LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shed").unwrap(), "missing {}; on screen: {:?}", "text:said:shed", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DC_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("DC_BODY".into(), "QV1S0".into()), ("DC_DEMAND".into(), "QV2S0".into()), ("DC_DISMISS".into(), "QV3S0".into()), ("DC_KW".into(), "QV4S0".into()), ("DC_MARKS".into(), "QV5S0 | QV5S1".into()), ("DC_TITLE".into(), "QV6S0".into()), ("DC_UNREAD".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_charge_alert().time("14:05").demand(92.0).peak(96.0).on_shed(move || said.set("shed".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_charge_alert().time("14:05").demand(92.0).peak(96.0).on_shed(move || said.set("shed".into())))))
}

#[test]
fn demand_charge_alert_overrides_copy() {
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
