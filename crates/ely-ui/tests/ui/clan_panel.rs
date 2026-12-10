//! 2145 ClanPanel: generated from compose; renders and answers its checks.

use ely_game::{clan_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clan_panel().name("Iron Fen").tag("FEN").online(3).on_leave(move || said.set("leave".into())))))
}

#[test]
fn clan_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE CLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}
