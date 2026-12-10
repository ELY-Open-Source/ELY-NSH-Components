//! 2161 TradeWindow: generated from compose; renders and answers its checks.

use ely_game::{trade_window};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_window().partner("Bo").mine(vec!["Rope".into()]).on_accept(move |v: &bool| said.set(format!("accept {v}").into())))))
}

#[test]
fn trade_window_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACCEPT TRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept true").unwrap(), "missing {}; on screen: {:?}", "text:said:accept true", app.screen().texts());
}
