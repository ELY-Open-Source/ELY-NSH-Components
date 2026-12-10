//! 2041 AdSlot: generated from compose; renders and answers its checks.

use ely_media::{ad_slot};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ad_slot().headline("Boots").ratio(2.0).on_hide(move || said.set("hide".into())))))
}

#[test]
fn ad_slot_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Hide ad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Ad hidden.").unwrap(), "missing {}; on screen: {:?}", "text:Ad hidden.", app.screen().texts());
}
