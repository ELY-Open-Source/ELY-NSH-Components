//! 0560 MortgageRateTable: generated from compose; renders and answers its checks.

use ely_banking::{mortgage_rate_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mortgage_rate_table().rows(vec![vec!["30Y".into(), "K".into(), "6.9%".into()], vec!["15Y".into(), "K".into(), "6.1%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn mortgage_rate_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:15Y").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
