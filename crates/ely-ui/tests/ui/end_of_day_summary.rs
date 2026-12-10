//! 0797 EndOfDaySummary: generated from compose; renders and answers its checks.

use ely_logistics::{end_of_day_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(end_of_day_summary().values(vec!["38".into(), "4".into(), "112 KM".into(), "8.5 H".into()]).returns(vec!["1Z999AA1".into()])))
}

#[test]
fn end_of_day_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:112 KM").unwrap(), "missing {}; on screen: {:?}", "text:112 KM", app.screen().texts());
    assert!(app.screen().matches("text:1Z999AA1").unwrap(), "missing {}; on screen: {:?}", "text:1Z999AA1", app.screen().texts());
}
