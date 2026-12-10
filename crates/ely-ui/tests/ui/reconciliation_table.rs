//! 0544 ReconciliationTable: generated from compose; renders and answers its checks.

use ely_banking::{reconciliation_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(reconciliation_table().difference("-12.40").on_match(move || said.set("match".into())))))
}

#[test]
fn reconciliation_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MATCH SELECTED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:match").unwrap(), "missing {}; on screen: {:?}", "text:said:match", app.screen().texts());
}
