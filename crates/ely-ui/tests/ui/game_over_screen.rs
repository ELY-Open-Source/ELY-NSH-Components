//! 2105 GameOverScreen: generated from compose; renders and answers its checks.

use ely_game::{game_over_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_over_screen().open(true).lasted("12:04").score(4200).on_load(move || said.set("load".into())))))
}

#[test]
fn game_over_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD CHECKPOINT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:load").unwrap(), "missing {}; on screen: {:?}", "text:said:load", app.screen().texts());
}
