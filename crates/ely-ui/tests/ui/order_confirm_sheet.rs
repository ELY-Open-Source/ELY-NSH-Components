//! 0385 OrderConfirmSheet: generated from compose; renders and answers its checks.

use ely_finance::{order_confirm_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_confirm_sheet().open(true).terms(vec!["AAPL".into(), "BUY".into()]).on_close(move || said.set("close".into()))))
}

#[test]
fn order_confirm_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL").unwrap(), "missing {}; on screen: {:?}", "text:AAPL", app.screen().texts());
    app.press("text:CANCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}
