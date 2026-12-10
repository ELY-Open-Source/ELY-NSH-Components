//! 0694 CustomerList: generated from compose; renders and answers its checks.

use ely_commerce::{customer_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_list().rows(vec![vec!["ANA".into(), "a@n.example".into(), "4".into(), "$310".into(), "APR 2".into()]]).segments(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn customer_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ANA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
