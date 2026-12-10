//! 0891 SampleTracking: generated from compose; renders and answers its checks.

use ely_medical::{sample_tracking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sample_tracking().accession("ACC-7731042").stage(1).scans(vec!["Collected".into(), "Received at lab".into()]).times(vec!["08:02".into(), "08:40".into()])))
}

#[test]
fn sample_tracking_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RECEIVED AT LAB").unwrap(), "missing {}; on screen: {:?}", "text:RECEIVED AT LAB", app.screen().texts());
}
