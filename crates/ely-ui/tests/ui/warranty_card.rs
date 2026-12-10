//! 0660 WarrantyCard: generated from compose; renders and answers its checks.

use ely_commerce::{warranty_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warranty_card().product("LAMP").serial("SN-88412").used(0.25).ends("2027-04-02").on_claim(move || said.set("claim".into()))))
}

#[test]
fn warranty_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SN-88412").unwrap(), "missing {}; on screen: {:?}", "text:SN-88412", app.screen().texts());
    app.press("text:FILE CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim").unwrap(), "missing {}; on screen: {:?}", "text:said:claim", app.screen().texts());
}
