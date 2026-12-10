//! 1016 CampusMap: generated from compose; renders and answers its checks.

use ely_education::{campus_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campus_map().places(vec!["Library".into(), "Gym".into()]).kinds(vec!["Buildings".into(), "Sport".into()]).notes(vec!["08:00–22:00 · Main square".into(), "06:00–21:00 · East gate".into()])))
}

#[test]
fn campus_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GYM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:06:00–21:00 · East gate").unwrap(), "missing {}; on screen: {:?}", "text:06:00–21:00 · East gate", app.screen().texts());
}
