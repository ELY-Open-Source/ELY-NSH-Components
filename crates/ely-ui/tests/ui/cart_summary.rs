//! 0630 CartSummary: generated from compose; renders and answers its checks.

use ely_commerce::{cart_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_summary().amounts(vec![100.0, 10.0, 5.0, 8.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total 103.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total 103.00 USD", app.screen().texts());
    app.press("text:PROCEED TO CHECKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:checkout").unwrap(), "missing {}; on screen: {:?}", "text:said:checkout", app.screen().texts());
}
