//! 0432 CorrelationMatrix: generated from compose; renders and answers its checks.

use ely_finance::{correlation_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(correlation_matrix().assets(vec!["SPY".into(), "TLT".into()]).values(vec![vec![1.0, -0.3], vec![-0.3, 1.0]])))
}

#[test]
fn correlation_matrix_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Correlation matrix").unwrap(), "missing {}; on screen: {:?}", "label:Correlation matrix", app.screen().texts());
}
