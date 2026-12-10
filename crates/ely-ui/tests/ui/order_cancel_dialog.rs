//! 0661 OrderCancelDialog: generated from compose; renders and answers its checks.

use ely_commerce::{order_cancel_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_cancel_dialog().open(true).order("NS-1").on_close(move || said.set("close".into()))))
}

#[test]
fn order_cancel_dialog_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ORDERED BY MISTAKE").unwrap(), "missing {}; on screen: {:?}", "text:ORDERED BY MISTAKE", app.screen().texts());
}
