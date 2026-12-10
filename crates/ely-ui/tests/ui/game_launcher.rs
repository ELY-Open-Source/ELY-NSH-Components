//! 1662 GameLauncher: generated from compose; renders and answers its checks.

use ely_car::{game_launcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_launcher().games(vec!["Rally Run".into()]).players(vec!["1 player".into()]))))
}

#[test]
fn game_launcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/rally run/i").unwrap(), "missing {}; on screen: {:?}", "text:/rally run/i", app.screen().texts());
}
