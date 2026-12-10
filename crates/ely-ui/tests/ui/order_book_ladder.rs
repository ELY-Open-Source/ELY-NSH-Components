//! 0365 OrderBookLadder: generated from compose; renders and answers its checks.

use ely_finance::{order_book_ladder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_book_ladder().bids(vec![vec![189.30, 400.0], vec![189.29, 900.0]]).asks(vec![vec![189.31, 300.0]]).decimals(2u32)
    .on_price(move |p: &f64| said.set(format!("price {p}").into()))))
}

#[test]
fn order_book_ladder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:189.29").unwrap(), "missing {}; on screen: {:?}", "text:189.29", app.screen().texts());
    app.press("text:189.29").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:price 189.29").unwrap(), "missing {}; on screen: {:?}", "text:said:price 189.29", app.screen().texts());
}
