//! 2259 YieldChart: generated from compose; renders and answers its checks.

use ely_industry::{yield_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(yield_chart().ticks(vec!["W1".into(), "W2".into()]).yields(vec![96.0, 98.5]).target(97.0))))
}

#[test]
fn yield_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/First-pass yield/").unwrap(), "missing {}; on screen: {:?}", "label:/First-pass yield/", app.screen().texts());
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}
