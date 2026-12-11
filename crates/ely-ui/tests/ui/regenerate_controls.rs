//! 2537 RegenerateControls: generated from compose; renders and answers its checks.

use ely_ai::{regenerate_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regenerate_controls().text("Answer").version(2).versions(3).on_regenerate(move || said.set("again".into())))))
}

#[test]
fn regenerate_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REGENERATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again").unwrap(), "missing {}; on screen: {:?}", "text:said:again", app.screen().texts());
}
