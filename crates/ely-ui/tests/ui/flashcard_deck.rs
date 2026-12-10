//! 0941 FlashcardDeck: generated from compose; renders and answers its checks.

use ely_education::{flashcard_deck};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flashcard_deck().fronts(vec!["Median".into(), "Mode".into()]).backs(vec!["The middle value".into(), "The most common value".into()]).on_grade(move |g: &u32| said.set(format!("grade {g}").into()))))
}

#[test]
fn flashcard_deck_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLIP CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:The middle value").unwrap(), "missing {}; on screen: {:?}", "text:The middle value", app.screen().texts());
    app.press("text:GOOD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grade 2").unwrap(), "missing {}; on screen: {:?}", "text:said:grade 2", app.screen().texts());
    assert!(app.screen().matches("text:Mode").unwrap(), "missing {}; on screen: {:?}", "text:Mode", app.screen().texts());
}
