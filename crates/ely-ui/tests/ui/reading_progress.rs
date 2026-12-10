//! 1968 ReadingProgress: generated from compose; renders and answers its checks.

use ely_media::{reading_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reading_progress().read(0.5).minutes(8))))
}

#[test]
fn reading_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4/").unwrap(), "missing {}; on screen: {:?}", "text:/4/", app.screen().texts());
}
