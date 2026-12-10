//! 1832 WeatherForecastTrip: generated from compose; renders and answers its checks.

use ely_travel::{weather_forecast_trip};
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
