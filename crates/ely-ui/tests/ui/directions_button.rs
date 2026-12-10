//! 1814 DirectionsButton: generated from compose; renders and answers its checks.

use ely_travel::{directions_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(directions_button().eta("12 min").mode(2).on_go(move |m: &u32| said.set(format!("go {m}").into())))))
}

#[test]
fn directions_button_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12 min/i").unwrap(), "missing {}; on screen: {:?}", "text:/12 min/i", app.screen().texts());
}
