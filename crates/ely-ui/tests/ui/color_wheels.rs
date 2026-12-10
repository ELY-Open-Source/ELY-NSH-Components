//! 1406 ColorWheels: generated from compose; renders and answers its checks.

use ely_video::{ColorWheelsEvent, color_wheels};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_wheels().values(vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.5]).levels(vec![0.0, 0.0, 0.0]).on_level(move |e: &ColorWheelsEvent| if let ColorWheelsEvent::Level(i, _) = e { said.set(format!("level {i}").into()) }))))
}

#[test]
fn color_wheels_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Lift/").unwrap(), "missing {}; on screen: {:?}", "label:/Lift/", app.screen().texts());
}
