//! 0827 CopayEstimator: generated from compose; renders and answers its checks.

use ely_medical::{copay_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(copay_estimator().services(vec!["MRI".into(), "X-ray".into()]).prices(vec![1000.0, 200.0]).remaining(300.0).share(20.0).currency("NOK")))
}

#[test]
fn copay_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated copay 440.00 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Estimated copay 440.00 NOK", app.screen().texts());
}
