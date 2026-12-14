//! 1771 RideCostMeter: generated from compose; renders and answers its checks.

use ely_nsh_travel::{ride_cost_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_cost_meter().minutes(10.0).unlock(1.0).per_minute(0.25).cap(12.0))))
}

#[test]
fn ride_cost_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/0\\.25/").unwrap(), "missing {}; on screen: {:?}", "text:/0\\.25/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_CAP".into(), "QV0S0".into()), ("CM_CAP_READ".into(), "QV1S0 {value}".into()), ("CM_COST".into(), "QV2S0".into()), ("CM_CURRENCY".into(), "QV3S0".into()), ("CM_RATES".into(), "QV4S0".into()), ("CM_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_cost_meter().minutes(10.0).unlock(1.0).per_minute(0.25).cap(12.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_cost_meter().minutes(10.0).unlock(1.0).per_minute(0.25).cap(12.0))))
}

#[test]
fn ride_cost_meter_overrides_copy() {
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
