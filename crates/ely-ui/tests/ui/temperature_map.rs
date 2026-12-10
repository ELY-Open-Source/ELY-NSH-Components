//! 1568 TemperatureMap: generated from compose; renders and answers its checks.

use ely_home::{temperature_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(temperature_map().rooms(vec!["Kitchen".into(), "Office".into(), "Bedroom".into()]).values(vec![vec![21.0, 19.0, 18.0], vec![20.0, 20.0, 18.0]]))))
}

#[test]
fn temperature_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NOW").unwrap(), "missing {}; on screen: {:?}", "text:NOW", app.screen().texts());
}
