//! 2165 PriceTag: generated from compose; renders and answers its checks.

use ely_game::{price_tag};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(price_tag().price(15.0).was(20.0).currency("EUR"))))
}

#[test]
fn price_tag_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/25/").unwrap(), "missing {}; on screen: {:?}", "text:/25/", app.screen().texts());
    assert!(app.screen().matches("label:/Price/").unwrap(), "missing {}; on screen: {:?}", "label:/Price/", app.screen().texts());
}
