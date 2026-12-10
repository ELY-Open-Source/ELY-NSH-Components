//! 0944 PronunciationPractice: generated from compose; renders and answers its checks.

use ely_education::{pronunciation_practice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pronunciation_practice().phrase("Bonjour, ça va ?").sound("/bɔ̃ʒuʁ sa va/").peaks(vec![0.2, 0.6, 0.4]).score(0.8)))
}

#[test]
fn pronunciation_practice_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bonjour, ça va ?").unwrap(), "missing {}; on screen: {:?}", "text:Bonjour, ça va ?", app.screen().texts());
}
