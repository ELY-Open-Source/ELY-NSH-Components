//! 2111 ItemTooltip: generated from compose; renders and answers its checks.

use ely_nsh_game::{item_tooltip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(item_tooltip().name("Ashblade").kind("Rare sword").on_open(move || said.set("open".into())))))
}

#[test]
fn item_tooltip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASHBLADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
