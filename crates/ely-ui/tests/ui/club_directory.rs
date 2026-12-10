//! 1023 ClubDirectory: generated from compose; renders and answers its checks.

use ely_education::{club_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(club_directory().clubs(vec!["Chess".into(), "Robotics".into()]).kinds(vec!["Games".into(), "STEM".into()]).meets(vec!["Tue 15:30".into(), "Thu 15:30".into()]).blurbs(vec!["Play and learn openings.".into(), "Build a rover.".into()])))
}

#[test]
fn club_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STEM").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ROBOTICS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Build a rover.").unwrap(), "missing {}; on screen: {:?}", "text:Build a rover.", app.screen().texts());
}
