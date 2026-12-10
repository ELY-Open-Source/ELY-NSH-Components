//! 1090 SeatUsage: generated from compose; renders and answers its checks.

use ely_saas::{seat_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(seat_usage().used(8).total(10).pending(vec!["ola@nord.io".into()]).on_buy(move || said.set("buy".into())))))
}

#[test]
fn seat_usage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1").unwrap(), "missing {}; on screen: {:?}", "text:1", app.screen().texts());
    app.press("text:BUY SEATS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
