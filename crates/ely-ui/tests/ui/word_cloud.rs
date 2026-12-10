//! 0963 WordCloud: generated from compose; renders and answers its checks.

use ely_education::{word_cloud};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(word_cloud().prompt("One word for photosynthesis").words(vec!["light".into(), "sugar".into()]).counts(vec![9.0, 4.0])))
}

#[test]
fn word_cloud_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:One word for photosynthesis").unwrap(), "missing {}; on screen: {:?}", "text:One word for photosynthesis", app.screen().texts());
}
