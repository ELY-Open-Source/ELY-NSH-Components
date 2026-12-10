//! 0623 LiveShoppingCard: generated from compose; renders and answers its checks.

use ely_commerce::{live_shopping_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_shopping_card().title("LAMP HOUR").viewers(812).product("DESK LAMP").price("$49").on_buy(move || said.set("buy".into()))))
}

#[test]
fn live_shopping_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$49").unwrap(), "missing {}; on screen: {:?}", "text:$49", app.screen().texts());
    app.press("text:SHOP NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
