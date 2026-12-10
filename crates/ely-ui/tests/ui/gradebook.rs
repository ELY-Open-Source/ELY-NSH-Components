//! 0990 Gradebook: generated from compose; renders and answers its checks.

use ely_education::{gradebook};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gradebook().assignments(vec!["Quiz 1".into(), "Essay".into()]).students(vec!["Omar".into()]).marks(vec![vec!["80".into(), "90".into()]])))
}

#[test]
fn gradebook_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:85.0").unwrap(), "missing {}; on screen: {:?}", "text:85.0", app.screen().texts());
}
