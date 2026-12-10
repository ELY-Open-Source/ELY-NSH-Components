//! 0755 StockMovementLog: generated from compose; renders and answers its checks.

use ely_logistics::{stock_movement_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_movement_log().actors(vec!["ANA".into()]).actions(vec!["LP-1 × 4 DOCK 2 → A-01".into()]).kinds(vec!["x".into()]).times(vec!["09:10".into()])))
}

#[test]
fn stock_movement_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LP-1 × 4 DOCK 2 → A-01").unwrap(), "missing {}; on screen: {:?}", "text:LP-1 × 4 DOCK 2 → A-01", app.screen().texts());
}
