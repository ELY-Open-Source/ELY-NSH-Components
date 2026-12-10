//! 2094 LoadingScreen: generated from compose; renders and answers its checks.

use ely_game::{loading_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loading_screen().area("Harbor").value(40.0))))
}

#[test]
fn loading_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/HARBOR/i").unwrap(), "missing {}; on screen: {:?}", "text:/HARBOR/i", app.screen().texts());
    assert!(app.screen().matches("label:Loading area").unwrap(), "missing {}; on screen: {:?}", "label:Loading area", app.screen().texts());
}
