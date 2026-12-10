//! 2077 CompassBar: generated from compose; renders and answers its checks.

use ely_game::{compass_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compass_bar().heading(92.0))))
}

#[test]
fn compass_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:092").unwrap(), "missing {}; on screen: {:?}", "text:092", app.screen().texts());
    assert!(app.screen().matches("label:Compass bearing").unwrap(), "missing {}; on screen: {:?}", "label:Compass bearing", app.screen().texts());
}
