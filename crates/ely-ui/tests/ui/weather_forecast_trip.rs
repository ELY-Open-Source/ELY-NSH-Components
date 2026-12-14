//! 1832 WeatherForecastTrip: generated from compose; renders and answers its checks.

use ely_nsh_travel::{weather_forecast_trip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_forecast_trip().now("18").summary("Sun with light wind"))))
}

#[test]
fn weather_forecast_trip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/sun with light wind/i").unwrap(), "missing {}; on screen: {:?}", "text:/sun with light wind/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WF_AHEAD".into(), "QV0S0".into()), ("WF_DEGREE".into(), "QV1S0".into()), ("WF_NOW".into(), "QV2S0".into()), ("WF_SERIES".into(), "QV3S0 | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_forecast_trip().now("18").summary("Sun with light wind"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_forecast_trip().now("18").summary("Sun with light wind"))))
}

#[test]
fn weather_forecast_trip_overrides_copy() {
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
