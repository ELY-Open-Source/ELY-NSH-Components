//! 0665 FlashSaleCountdown: generated from compose; renders and answers its checks.

use ely_commerce::{flash_sale_countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_sale_countdown().ends(0.0).claimed(0.6).price("$29").was("$49").on_buy(move || said.set("buy".into()))))
}

#[test]
fn flash_sale_countdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$29").unwrap(), "missing {}; on screen: {:?}", "text:$29", app.screen().texts());
    app.press("text:CLAIM DEAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
