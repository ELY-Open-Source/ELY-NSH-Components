//! 0638 OrderReview: generated from compose; renders and answers its checks.

use ely_commerce::{order_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_review().rows(vec![vec!["LAMP".into(), "1".into(), "49.00".into()]]).total(49.0).currency("USD").on_place(move || said.set("place".into()))))
}

#[test]
fn order_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP").unwrap(), "missing {}; on screen: {:?}", "text:LAMP", app.screen().texts());
    app.press("text:PLACE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:place").unwrap(), "missing {}; on screen: {:?}", "text:said:place", app.screen().texts());
}
