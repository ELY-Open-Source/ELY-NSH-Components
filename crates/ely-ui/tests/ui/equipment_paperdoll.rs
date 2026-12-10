//! 2112 EquipmentPaperdoll: generated from compose; renders and answers its checks.

use ely_game::{equipment_paperdoll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(equipment_paperdoll().score(412.0).on_slot(move |i: &u32| said.set(format!("slot {i}").into())))))
}

#[test]
fn equipment_paperdoll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFFHAND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:slot 5").unwrap(), "missing {}; on screen: {:?}", "text:said:slot 5", app.screen().texts());
}
