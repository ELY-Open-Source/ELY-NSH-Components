//! 1812 OpeningHours: generated from compose; renders and answers its checks.

use ely_travel::{opening_hours};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(opening_hours().hours(vec!["8:00–18:00".into()]))))
}

#[test]
fn opening_hours_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/8:00–18:00/").unwrap(), "missing {}; on screen: {:?}", "text:/8:00–18:00/", app.screen().texts());
}
