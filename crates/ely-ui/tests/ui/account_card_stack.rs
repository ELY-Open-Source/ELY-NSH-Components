//! 0476 AccountCardStack: generated from compose; renders and answers its checks.

use ely_banking::{account_card_stack};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_card_stack().names(vec!["CHECKING".into(), "SAVINGS".into()]).balances(vec!["$10".into(), "$20".into()])
    .on_select(move |i: &u32| said.set(format!("select {i}").into()))))
}

#[test]
fn account_card_stack_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SAVINGS").unwrap(), "missing {}; on screen: {:?}", "text:SAVINGS", app.screen().texts());
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:select 1").unwrap(), "missing {}; on screen: {:?}", "text:said:select 1", app.screen().texts());
}
