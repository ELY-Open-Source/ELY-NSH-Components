//! 0384 OptionStrategyBuilder: generated from compose; renders and answers its checks.

use ely_finance::{option_strategy_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_strategy_builder().price(100.0).legs(vec![vec![1.0, 100.0, 1.0, 2.0]])))
}

#[test]
fn option_strategy_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:100.00").unwrap(), "missing {}; on screen: {:?}", "text:100.00", app.screen().texts());
    assert!(app.screen().matches("text:Call").unwrap(), "missing {}; on screen: {:?}", "text:Call", app.screen().texts());
}
