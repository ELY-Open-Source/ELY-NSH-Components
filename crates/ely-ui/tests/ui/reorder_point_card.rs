//! 0746 ReorderPointCard: generated from compose; renders and answers its checks.

use ely_logistics::{reorder_point_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reorder_point_card().sku("LP-1").stock(8.0).point(10.0).most(60.0).on_reorder(move || said.set("reorder".into()))))
}

#[test]
fn reorder_point_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE PO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reorder").unwrap(), "missing {}; on screen: {:?}", "text:said:reorder", app.screen().texts());
}
