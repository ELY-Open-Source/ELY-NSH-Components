//! 0914 SleepStagesChart: generated from compose; renders and answers its checks.

use ely_medical::{sleep_stages_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sleep_stages_chart().night("TUE 9 DEC").nights(vec!["TUE".into()]).stages(vec![vec![30.0], vec![90.0], vec![200.0], vec![60.0]])))
}

#[test]
fn sleep_stages_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TUE 9 DEC").unwrap(), "missing {}; on screen: {:?}", "text:TUE 9 DEC", app.screen().texts());
}
