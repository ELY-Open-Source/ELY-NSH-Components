//! 2129 PartyPanel: generated from compose; renders and answers its checks.

use ely_game::{party_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(party_panel().members(vec!["Ana".into(), "Bo".into()]).room(4).on_invite(move || said.set("invite".into())))))
}

#[test]
fn party_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEADER").unwrap(), "missing {}; on screen: {:?}", "text:LEADER", app.screen().texts());
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite").unwrap(), "missing {}; on screen: {:?}", "text:said:invite", app.screen().texts());
}
