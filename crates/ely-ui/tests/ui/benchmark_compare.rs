//! 0409 BenchmarkCompare: generated from compose; renders and answers its checks.

use ely_finance::{benchmark_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(benchmark_compare().portfolio(vec![0.0, 12.0]).benchmarks(vec![vec![0.0, 9.0]]).names(vec!["SPX".into()])))
}

#[test]
fn benchmark_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+3.00").unwrap(), "missing {}; on screen: {:?}", "text:+3.00", app.screen().texts());
}
