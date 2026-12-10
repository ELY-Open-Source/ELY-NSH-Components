//! 0780 StopSequenceList: generated from compose; renders and answers its checks.

use ely_logistics::{stop_sequence_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stop_sequence_list().stops(vec!["STORGATA 4".into(), "TOLLBUGATA 9".into()])))
}

#[test]
fn stop_sequence_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STORGATA 4").unwrap(), "missing {}; on screen: {:?}", "text:STORGATA 4", app.screen().texts());
}
