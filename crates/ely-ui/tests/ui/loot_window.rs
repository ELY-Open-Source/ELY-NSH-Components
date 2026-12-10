//! 2116 LootWindow: generated from compose; renders and answers its checks.

use ely_game::{loot_window};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loot_window().source("Chest").items(vec!["Rope".into()]).on_take_all(move || said.set("all".into())))))
}

#[test]
fn loot_window_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TAKE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
