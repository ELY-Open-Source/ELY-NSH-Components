//! 0628 CartLineItem: generated from compose; renders and answers its checks.

use ely_commerce::{cart_line_item};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_line_item().name("LAMP").detail("OAK").price(49.0).quantity(2).currency("USD").on_remove(move || said.set("remove".into()))))
}

#[test]
fn cart_line_item_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Line total 98.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Line total 98.00 USD", app.screen().texts());
    app.press("label:Remove item").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}
