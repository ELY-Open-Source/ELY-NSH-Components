//! 0999 AnnouncementComposer: generated from compose; renders and answers its checks.

use ely_education::{announcement_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(announcement_composer().classes(vec!["7A".into(), "7B".into()])))
}

#[test]
fn announcement_composer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7B").unwrap(), "missing {}; on screen: {:?}", "text:7B", app.screen().texts());
}
