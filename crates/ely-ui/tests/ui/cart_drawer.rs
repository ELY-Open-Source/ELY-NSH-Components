//! 0627 CartDrawer: generated from compose; renders and answers its checks.

use ely_commerce::{cart_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_drawer().names(vec!["LAMP".into()]).quantities(vec![2]).prices(vec![49.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_drawer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN CART").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Subtotal 98.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Subtotal 98.00 USD", app.screen().texts());
    app.press("text:CHECKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:checkout").unwrap(), "missing {}; on screen: {:?}", "text:said:checkout", app.screen().texts());
}
