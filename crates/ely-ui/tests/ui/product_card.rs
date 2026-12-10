//! 0589 ProductCard: generated from compose; renders and answers its checks.

use ely_commerce::{product_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_card().title("LAMP").price("$49").was("$65").stars(4).on_add(move || said.set("add".into()))))
}

#[test]
fn product_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$49").unwrap(), "missing {}; on screen: {:?}", "text:$49", app.screen().texts());
    app.press("text:ADD TO CART").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
