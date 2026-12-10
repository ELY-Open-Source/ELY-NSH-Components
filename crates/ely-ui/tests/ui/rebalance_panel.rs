//! 0410 RebalancePanel: generated from compose; renders and answers its checks.

use ely_finance::{rebalance_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(rebalance_panel().holdings(vec!["VTI".into(), "BND".into()]).weights(vec![70.0, 30.0]).value(1000.0).on_run(move |t: &Vec<f64>| said.set(format!("run {}", t.len()).into())))))
}

#[test]
fn rebalance_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:VTI").unwrap(), "missing {}; on screen: {:?}", "label:VTI", app.screen().texts());
    app.press("text:SUBMIT REBALANCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 2").unwrap(), "missing {}; on screen: {:?}", "text:said:run 2", app.screen().texts());
}
