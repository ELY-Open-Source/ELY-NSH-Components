//! 2442 WeatherRadar: generated from compose; renders and answers its checks.

use ely_gov::{weather_radar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_radar().frames(vec!["asset:/gallery/assets/take1.png".into()]).times(vec!["14:20".into()]))))
}

#[test]
fn weather_radar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^14:20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^14:20$/i", app.screen().texts());
    assert!(app.screen().matches("text:LIGHT").unwrap(), "missing {}; on screen: {:?}", "text:LIGHT", app.screen().texts());
}
