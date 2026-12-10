//! 0390 AlgoOrderPanel: generated from compose; renders and answers its checks.

use ely_finance::{algo_order_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(algo_order_panel().qty(1000.0).filled(250.0).window(vec!["09:30".into(), "16:00".into()]).on_start(move |e: &ely_finance::AlgoOrderPanelEvent| { if let ely_finance::AlgoOrderPanelEvent::Start(s, r) = e { said.set(format!("start {s} {r}").into()) } })))
}

#[test]
fn algo_order_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START ALGO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0 10").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0 10", app.screen().texts());
}
