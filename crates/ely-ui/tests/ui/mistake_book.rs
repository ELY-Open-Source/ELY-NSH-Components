//! 0986 MistakeBook: generated from compose; renders and answers its checks.

use ely_education::{mistake_book};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mistake_book().questions(vec!["7 × 8?".into(), "Past of go?".into()]).subjects(vec!["Maths".into(), "English".into()]).answers(vec!["56".into(), "went".into()]).on_retry(move |i: &u32| said.set(format!("retry {i}").into()))))
}

#[test]
fn mistake_book_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAST OF GO?").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:went").unwrap(), "missing {}; on screen: {:?}", "text:went", app.screen().texts());
    app.press("text:RETRY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retry 1").unwrap(), "missing {}; on screen: {:?}", "text:said:retry 1", app.screen().texts());
}
