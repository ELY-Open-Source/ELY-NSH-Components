//! 2210 SparePartsInventory: generated from compose; renders and answers its checks.

use ely_industry::{spare_parts_inventory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spare_parts_inventory().rows(vec![vec!["Seal kit".into(), "B-12".into(), "1".into(), "4".into()]]).low(vec![0]).on_reorder(move |i: &u32| said.set(format!("reorder {i}").into())))))
}

#[test]
fn spare_parts_inventory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Seal kit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Highlighted parts are below minimum stock level.").unwrap(), "missing {}; on screen: {:?}", "text:Highlighted parts are below minimum stock level.", app.screen().texts());
    app.press("text:REORDER LOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reorder 0").unwrap(), "missing {}; on screen: {:?}", "text:said:reorder 0", app.screen().texts());
}
