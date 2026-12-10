//! 0960 ReactionsBar: generated from compose; renders and answers its checks.

use ely_education::{reactions_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reactions_bar().counts(vec![4, 1, 0, 2]).on_pace(move |i: &u32| said.set(format!("pace {i}").into()))))
}

#[test]
fn reactions_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TOO FAST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pace 2").unwrap(), "missing {}; on screen: {:?}", "text:said:pace 2", app.screen().texts());
}
