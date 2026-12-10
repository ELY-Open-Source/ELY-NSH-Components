//! 2090 TitleScreen: generated from compose; renders and answers its checks.

use ely_game::{title_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(title_screen().title("RIFT").build("1.0.2").on_start(move || said.set("start".into())))))
}

#[test]
fn title_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRESS START").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
