//! 1734 MatchingAnimation: generated from compose; renders and answers its checks.

use ely_travel::{matching_animation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(matching_animation().searched(40.0).on_stop(move || said.set("stop".into())))))
}

#[test]
fn matching_animation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL SEARCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop").unwrap(), "missing {}; on screen: {:?}", "text:said:stop", app.screen().texts());
}
