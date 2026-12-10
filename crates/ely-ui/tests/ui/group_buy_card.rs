//! 0673 GroupBuyCard: generated from compose; renders and answers its checks.

use ely_commerce::{group_buy_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_buy_card().names(vec!["ANA".into()]).needed(3).price("$19").solo("$29").on_join(move || said.set("join".into()))))
}

#[test]
fn group_buy_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$19").unwrap(), "missing {}; on screen: {:?}", "text:$19", app.screen().texts());
    app.press("text:JOIN GROUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join").unwrap(), "missing {}; on screen: {:?}", "text:said:join", app.screen().texts());
}
