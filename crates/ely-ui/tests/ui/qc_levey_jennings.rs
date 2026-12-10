//! 0892 QcLeveyJennings: generated from compose; renders and answers its checks.

use ely_medical::{qc_levey_jennings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qc_levey_jennings().runs(vec!["1".into(), "2".into()]).values(vec![5.0, 6.2]).mean(5.0).sd(0.3).unit("mmol/L")))
}

#[test]
fn qc_levey_jennings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Westgard rule Violation").unwrap(), "missing {}; on screen: {:?}", "label:Westgard rule Violation", app.screen().texts());
}
