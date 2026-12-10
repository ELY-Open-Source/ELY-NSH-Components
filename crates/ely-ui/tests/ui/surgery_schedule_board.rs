//! 0872 SurgeryScheduleBoard: generated from compose; renders and answers its checks.

use ely_medical::{surgery_schedule_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(surgery_schedule_board().theatres(vec!["OR 1".into(), "OR 2".into()]).cases(vec![vec!["0".into(), "8".into(), "2".into(), "Hip replacement".into()], vec!["1".into(), "9".into(), "1".into(), "Appendectomy".into()]])))
}

#[test]
fn surgery_schedule_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HIP REPLACEMENT").unwrap(), "missing {}; on screen: {:?}", "text:HIP REPLACEMENT", app.screen().texts());
    app.press("text:OR 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:APPENDECTOMY").unwrap(), "missing {}; on screen: {:?}", "text:APPENDECTOMY", app.screen().texts());
}
