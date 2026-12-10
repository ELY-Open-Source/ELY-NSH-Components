//! 0592 ProductTitlePrice: generated from compose; renders and answers its checks.

use ely_commerce::{product_title_price};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_title_price().brand("NORD").title("LAMP").price(39.0).was(52.0).currency("USD").stars(4).reviews(18).on_reviews(move || said.set("reviews".into()))))
}

#[test]
fn product_title_price_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Price 39.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Price 39.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:NORD").unwrap(), "missing {}; on screen: {:?}", "text:NORD", app.screen().texts());
}
