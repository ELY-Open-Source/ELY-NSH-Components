//! 0419 FinancialStatements: generated from compose; renders and answers its checks.

use ely_finance::{financial_statements};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(financial_statements().periods(vec!["FY24".into()]).statements(vec![vec![vec!["REVENUE".into(), "391.0".into()]]]).on_basis(move |i: &u32| said.set(format!("basis {i}").into()))))
}

#[test]
fn financial_statements_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:391.0").unwrap(), "missing {}; on screen: {:?}", "text:391.0", app.screen().texts());
    app.press("text:QUARTERLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:basis 1").unwrap(), "missing {}; on screen: {:?}", "text:said:basis 1", app.screen().texts());
}
