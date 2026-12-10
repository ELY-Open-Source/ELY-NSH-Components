//! 0716 RateCompareTable: generated from compose; renders and answers its checks.

use ely_logistics::{rate_compare_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rate_compare_table().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).features(vec!["PRICE".into()]).values(vec![vec!["$12".into(), "$15".into()]]).best("NORDPOST").on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn rate_compare_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:FJORDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOK CARRIER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}
