//! 2638 DriftDetection: generated from compose; renders and answers its checks.

use ely_ai::{drift_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drift_detection().score(0.4).limit(0.25).groups(vec!["Length".into()]).values(vec![vec![10.0, 20.0, 30.0]]))))
}

#[test]
fn drift_detection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Drift status Drifted/i").unwrap(), "missing {}; on screen: {:?}", "label:/Drift status Drifted/i", app.screen().texts());
}
