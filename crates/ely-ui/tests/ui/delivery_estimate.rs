//! 0596 DeliveryEstimate: generated from compose; renders and answers its checks.

use ely_commerce::{delivery_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_estimate().code("98101").methods(vec!["STANDARD".into(), "EXPRESS".into()]).windows(vec!["APR 14".into(), "APR 11".into()]).on_check(move |c: &String| said.set(format!("check {c}").into()))))
}

#[test]
fn delivery_estimate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:check 98101").unwrap(), "missing {}; on screen: {:?}", "text:said:check 98101", app.screen().texts());
    assert!(app.screen().matches("text:APR 14").unwrap(), "missing {}; on screen: {:?}", "text:APR 14", app.screen().texts());
}
