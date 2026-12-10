//! 1530 AwayModeToggle: generated from compose; renders and answers its checks.

use ely_home::{away_mode_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(away_mode_toggle().on_change(move |v: &bool| said.set(format!("away {v}").into())))))
}

#[test]
fn away_mode_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Away mode/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:away true").unwrap(), "missing {}; on screen: {:?}", "text:said:away true", app.screen().texts());
}
