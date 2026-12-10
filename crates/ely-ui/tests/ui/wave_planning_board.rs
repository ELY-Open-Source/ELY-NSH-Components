//! 0729 WavePlanningBoard: generated from compose; renders and answers its checks.

use ely_logistics::{wave_planning_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(wave_planning_board().waves(vec!["WAVE 1".into(), "WAVE 2".into()]).starts(vec![1, 3]).hours(vec![2, 2]).orders(vec!["NS-1".into()]).lanes(vec![0])))
}

#[test]
fn wave_planning_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NS-1").unwrap(), "missing {}; on screen: {:?}", "text:NS-1", app.screen().texts());
}
