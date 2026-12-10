//! 1502 DimmerSlider: generated from compose; renders and answers its checks.

use ely_home::{dimmer_slider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dimmer_slider().name("Lounge").level(40.0))))
}

#[test]
fn dimmer_slider_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/lounge/i").unwrap(), "missing {}; on screen: {:?}", "label:/lounge/i", app.screen().texts());
}
