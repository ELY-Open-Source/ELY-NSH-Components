//! 0438 VarPanel: generated from compose; renders and answers its checks.

use ely_finance::{var_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(var_panel().pnl((0..100).map(|i| i as f64 - 50.0).collect::<Vec<_>>()).bins(vec!["A".into(), "B".into()])))
}

#[test]
fn var_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated VaR 45").unwrap(), "missing {}; on screen: {:?}", "label:Estimated VaR 45", app.screen().texts());
    app.press("text:99%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Estimated VaR 49").unwrap(), "missing {}; on screen: {:?}", "label:Estimated VaR 49", app.screen().texts());
}
