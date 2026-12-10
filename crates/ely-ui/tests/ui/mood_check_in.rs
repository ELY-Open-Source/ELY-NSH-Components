//! 0923 MoodCheckIn: generated from compose; renders and answers its checks.

use ely_medical::{mood_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mood_check_in().week(vec![3.0, 4.0]).factors(vec!["SLEEP".into()])))
}

#[test]
fn mood_check_in_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOW DO YOU FEEL TODAY?").unwrap(), "missing {}; on screen: {:?}", "text:HOW DO YOU FEEL TODAY?", app.screen().texts());
}
