//! 0969 AssignmentCard: generated from compose; renders and answers its checks.

use ely_education::{assignment_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_card().title("Essay: Rivers").course("Geography").brief("800 words on a river you know.").on_open(move || said.set("open".into()))))
}

#[test]
fn assignment_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
