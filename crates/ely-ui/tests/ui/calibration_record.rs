//! 2217 CalibrationRecord: generated from compose; renders and answers its checks.

use ely_industry::{calibration_record};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(calibration_record().instrument("PT-114").terms(vec!["Range".into()]).details(vec!["0-10 bar".into()]).rows(vec![vec!["5.00".into(), "5.06".into(), "5.01".into(), "0.1%".into()]]).verified(true))))
}

#[test]
fn calibration_record_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0-10 bar").unwrap(), "missing {}; on screen: {:?}", "text:0-10 bar", app.screen().texts());
    assert!(app.screen().matches("text:PASS").unwrap(), "missing {}; on screen: {:?}", "text:PASS", app.screen().texts());
}
