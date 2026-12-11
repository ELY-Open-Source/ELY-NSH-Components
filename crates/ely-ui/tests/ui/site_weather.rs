//! 2335 SiteWeather: generated from compose; renders and answers its checks.

use ely_energy::{site_weather};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(site_weather().now(vec!["-2 °C".into()]).gust(27.0))))
}

#[test]
fn site_weather_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-2 °C").unwrap(), "missing {}; on screen: {:?}", "text:-2 °C", app.screen().texts());
    assert!(app.screen().matches("label:/High-wind cutout Above cutout/i").unwrap(), "missing {}; on screen: {:?}", "label:/High-wind cutout Above cutout/i", app.screen().texts());
}
