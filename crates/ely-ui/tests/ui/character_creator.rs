//! 2120 CharacterCreator: generated from compose; renders and answers its checks.

use ely_game::{character_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(character_creator().name("Mira").on_random(move || said.set("random".into())))))
}

#[test]
fn character_creator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RANDOMIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:random").unwrap(), "missing {}; on screen: {:?}", "text:said:random", app.screen().texts());
}
