//! 2106 VictoryScreen: generated from compose; renders and answers its checks.

use ely_game::{victory_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(victory_screen().rank(4).xp(60.0).gained(320).on_continue(move || said.set("go".into())))))
}

#[test]
fn victory_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}
