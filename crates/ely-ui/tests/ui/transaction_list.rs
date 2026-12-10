//! 0477 TransactionList: generated from compose; renders and answers its checks.

use ely_banking::{transaction_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_list().rows(vec![vec!["APR 2".into(), "Coffee".into(), "-4.50".into()], vec!["APR 1".into(), "Rent".into(), "-900.00".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn transaction_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Rent · -900.00").unwrap(), "missing {}; on screen: {:?}", "text:Rent · -900.00", app.screen().texts());
    app.press("text:Rent · -900.00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
