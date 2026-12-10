//! 0862 ClinicalAlertBanner: generated from compose; renders and answers its checks.

use ely_medical::{clinical_alert_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinical_alert_banner().title("Drug interaction").body("Warfarin with aspirin raises bleeding risk.").severity(2).on_review(move || said.set("review".into()))))
}

#[test]
fn clinical_alert_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Warfarin with aspirin raises bleeding risk.").unwrap(), "missing {}; on screen: {:?}", "text:Warfarin with aspirin raises bleeding risk.", app.screen().texts());
    app.press("text:REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}
