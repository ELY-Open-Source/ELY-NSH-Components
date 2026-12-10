//! 0366 DepthChart: generated from compose; renders and answers its checks.

use ely_finance::{depth_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(depth_chart().bids(vec![9.0, 5.0, 2.0]).asks(vec![1.0, 4.0, 8.0]).mid("189.30")))
}

#[test]
fn depth_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:189.30").unwrap(), "missing {}; on screen: {:?}", "text:189.30", app.screen().texts());
    assert!(app.screen().matches("label:Market depth").unwrap(), "missing {}; on screen: {:?}", "label:Market depth", app.screen().texts());
}
