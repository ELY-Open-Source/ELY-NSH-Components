//! 2158 LimitedOffer: generated from compose; renders and answers its checks.

use ely_game::{limited_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(limited_offer().title("Ember pack").price("$4.99").gone(62.0).on_buy(move || said.set("buy".into())))))
}

#[test]
fn limited_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/4\\.99/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
