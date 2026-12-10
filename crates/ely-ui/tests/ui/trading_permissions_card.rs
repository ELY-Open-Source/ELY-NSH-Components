//! 0465 TradingPermissionsCard: generated from compose; renders and answers its checks.

use ely_finance::{trading_permissions_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trading_permissions_card().on_request(move |p: &Vec<String>| said.set(format!("request {}", p.len()).into()))))
}

#[test]
fn trading_permissions_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST ACCESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request 0").unwrap(), "missing {}; on screen: {:?}", "text:said:request 0", app.screen().texts());
}
