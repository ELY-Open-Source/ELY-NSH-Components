//! 1209 IncidentCommand: generated from compose; renders and answers its checks.

use ely_devtools::{incident_command};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_command().title("API down").severity(1).roles(vec!["Ada".into(), "Lin".into(), "Sam".into()]).tasks(vec!["Page DB team".into()]))))
}

#[test]
fn incident_command_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:API DOWN").unwrap(), "missing {}; on screen: {:?}", "text:API DOWN", app.screen().texts());
    app.press("label:Page DB team").unwrap();
    assert!(app.settle(), "the app never settled");
}
