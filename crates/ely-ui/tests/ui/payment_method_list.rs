//! 0533 PaymentMethodList: generated from compose; renders and answers its checks.

use ely_banking::{payment_method_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_method_list().methods(vec!["VISA 4821".into(), "BANK 1920".into()]).on_add(move || said.set("add".into()))))
}

#[test]
fn payment_method_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BANK 1920").unwrap(), "missing {}; on screen: {:?}", "text:BANK 1920", app.screen().texts());
    app.press("text:ADD METHOD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
