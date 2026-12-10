//! 2151 PurchaseConfirm: generated from compose; renders and answers its checks.

use ely_game::{purchase_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(purchase_confirm().open(true).item("Cape").price(300.0).coin(900.0).on_confirm(move || said.set("buy".into())))))
}

#[test]
fn purchase_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
