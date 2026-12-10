//! 1018 StaffDirectory: generated from compose; renders and answers its checks.

use ely_education::{staff_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(staff_directory().names(vec!["Ms Lund".into(), "Mr Berg".into()]).roles(vec!["Maths · B12".into(), "Science · Lab 2".into()]).departments(vec!["Maths".into(), "Science".into()])))
}

#[test]
fn staff_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCIENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Maths · B12").unwrap(), "still shows {}; on screen: {:?}", "text:Maths · B12", app.screen().texts());
    assert!(app.screen().matches("text:Science · Lab 2").unwrap(), "missing {}; on screen: {:?}", "text:Science · Lab 2", app.screen().texts());
}
