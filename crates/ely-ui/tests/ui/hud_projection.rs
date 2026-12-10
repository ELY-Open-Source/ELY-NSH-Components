//! 1629 HudProjection: generated from compose; renders and answers its checks.

use ely_car::{hud_projection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hud_projection().speed(72.0).limit("80").turn("Exit 12").distance("400 m"))))
}

#[test]
fn hud_projection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/exit 12/i").unwrap(), "missing {}; on screen: {:?}", "text:/exit 12/i", app.screen().texts());
}
