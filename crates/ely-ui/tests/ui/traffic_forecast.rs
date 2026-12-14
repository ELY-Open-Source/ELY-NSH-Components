//! 2485 TrafficForecast: generated from compose; renders and answers its checks.

use ely_nsh_gov::{traffic_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_forecast().hours(vec!["16".into(), "17".into()]).counted(vec![1800.0]).forecast(vec![1800.0, 2600.0]).peak("17:30").on_horizon(move |i: &u32| said.set(format!("horizon {i}").into())))))
}

#[test]
fn traffic_forecast_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/17:30/i").unwrap(), "missing {}; on screen: {:?}", "text:/17:30/i", app.screen().texts());
    app.press("text:24 HOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:horizon 2").unwrap(), "missing {}; on screen: {:?}", "text:said:horizon 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TC_ADVICE".into(), "QV0S0".into()), ("TC_AHEAD".into(), "QV1S0".into()), ("TC_CHART".into(), "QV2S0".into()), ("TC_HORIZONS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("TC_PEAK".into(), "QV4S0 {time}".into()), ("TC_SERIES".into(), "QV5S0 | QV5S1".into()), ("TC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_forecast().hours(vec!["16".into(), "17".into()]).counted(vec![1800.0]).forecast(vec![1800.0, 2600.0]).peak("17:30").on_horizon(move |i: &u32| said.set(format!("horizon {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_forecast().hours(vec!["16".into(), "17".into()]).counted(vec![1800.0]).forecast(vec![1800.0, 2600.0]).peak("17:30").on_horizon(move |i: &u32| said.set(format!("horizon {i}").into())))))
}

#[test]
fn traffic_forecast_overrides_copy() {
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
