//! 2152 LootboxOpen: generated from compose; renders and answers its checks.

use ely_game::{lootbox_open};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lootbox_open().item("Ashblade").rarity(4).left(2).on_open(move || said.set("open".into())))))
}

#[test]
fn lootbox_open_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN CRATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
    assert!(app.screen().matches("text:/Ashblade/i").unwrap(), "missing {}; on screen: {:?}", "text:/Ashblade/i", app.screen().texts());
}
