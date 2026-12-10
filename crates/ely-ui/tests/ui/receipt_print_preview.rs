//! 0548 ReceiptPrintPreview: generated from compose; renders and answers its checks.

use ely_banking::{receipt_print_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(receipt_print_preview().shop("NORD CAFE").total("$9.40").code("R-1042").on_print(move || said.set("print".into())))))
}

#[test]
fn receipt_print_preview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRINT RECEIPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}
