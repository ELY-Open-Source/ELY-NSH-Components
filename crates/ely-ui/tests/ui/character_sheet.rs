//! 2117 CharacterSheet: generated from compose; renders and answers its checks.

use ely_game::{character_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(character_sheet().name("Mira").job("Ranger").level(12))))
}

#[test]
fn character_sheet_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/RANGER/").unwrap(), "missing {}; on screen: {:?}", "text:/RANGER/", app.screen().texts());
    assert!(app.screen().matches("label:Core attributes").unwrap(), "missing {}; on screen: {:?}", "label:Core attributes", app.screen().texts());
}
