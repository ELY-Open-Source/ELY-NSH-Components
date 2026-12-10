//! 0838 DepartmentGrid: generated from compose; renders and answers its checks.

use ely_medical::{department_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(department_grid().departments(vec!["Cardiology".into()]).places(vec!["Block B · Floor 2".into()])))
}

#[test]
fn department_grid_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Block B · Floor 2").unwrap(), "missing {}; on screen: {:?}", "text:Block B · Floor 2", app.screen().texts());
}
