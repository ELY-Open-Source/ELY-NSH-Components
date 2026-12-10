//! 0646 OrderList: generated from compose; renders and answers its checks.

use ely_commerce::{order_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_list().rows(vec![vec!["NS-1".into(), "APR 2".into(), "$49".into(), "IN TRANSIT".into()], vec!["NS-2".into(), "APR 4".into(), "$9".into(), "REFUNDED".into()]]).states(vec![2, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn order_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETURNED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:NS-1").unwrap(), "still shows {}; on screen: {:?}", "text:NS-1", app.screen().texts());
    app.press("text:NS-2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
