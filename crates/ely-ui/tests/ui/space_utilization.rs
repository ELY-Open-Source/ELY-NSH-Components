//! 0809 SpaceUtilization: generated from compose; renders and answers its checks.

use ely_logistics::{space_utilization};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(space_utilization().uses(vec!["STORAGE".into(), "STAGING".into()]).areas(vec![8000.0, 1200.0]).filled(81.0)))
}

#[test]
fn space_utilization_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAGING").unwrap(), "missing {}; on screen: {:?}", "text:STAGING", app.screen().texts());
}
