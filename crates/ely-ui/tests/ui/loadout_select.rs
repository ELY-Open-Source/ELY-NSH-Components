//! 2135 LoadoutSelect: generated from compose; renders and answers its checks.

use ely_game::{LoadoutSelectEvent, loadout_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loadout_select().choices(vec![vec!["Bow".into(), "Spear".into()]]).on_equip(move |e: &LoadoutSelectEvent| if let LoadoutSelectEvent::Equip(s, c) = e { said.set(format!("equip {s} {c}").into()) }))))
}

#[test]
fn loadout_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EQUIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:equip 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:equip 0 0", app.screen().texts());
}
