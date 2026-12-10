//! 2110 ItemSlot: generated from compose; renders and answers its checks.

use ely_game::{item_slot};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(item_slot().name("Torch").count(3).on_use(move || said.set("use".into()))).child(item_slot()))))
}

#[test]
fn item_slot_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:USE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use").unwrap(), "missing {}; on screen: {:?}", "text:said:use", app.screen().texts());
    assert!(app.screen().matches("text:EMPTY SLOT").unwrap(), "missing {}; on screen: {:?}", "text:EMPTY SLOT", app.screen().texts());
}
