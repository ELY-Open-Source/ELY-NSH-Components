//! 2146 SpectatorControls: generated from compose; renders and answers its checks.

use ely_game::{spectator_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spectator_controls().players(vec!["Ana".into()]).length(600.0).speed(1.0).on_camera(move |i: &u32| said.set(format!("camera {i}").into())))))
}

#[test]
fn spectator_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FREE CAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:camera 2").unwrap(), "missing {}; on screen: {:?}", "text:said:camera 2", app.screen().texts());
}
