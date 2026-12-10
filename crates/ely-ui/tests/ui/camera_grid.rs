//! 1540 CameraGrid: generated from compose; renders and answers its checks.

use ely_home::{camera_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_grid().names(vec!["Porch".into(), "Garage".into()]).sources(vec![SharedString::default(), SharedString::default()]))))
}

#[test]
fn camera_grid_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/porch/i").unwrap(), "missing {}; on screen: {:?}", "text:/porch/i", app.screen().texts());
}
