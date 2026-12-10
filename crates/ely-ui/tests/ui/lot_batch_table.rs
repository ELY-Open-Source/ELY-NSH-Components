//! 0743 LotBatchTable: generated from compose; renders and answers its checks.

use ely_logistics::{lot_batch_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lot_batch_table().rows(vec![vec!["LP-1".into(), "40".into(), "".into(), "".into()], vec!["LOT 2611".into(), "40".into(), "NOV 2".into(), "MAY 2".into()]]).depths(vec![0, 1]).held(1).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn lot_batch_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LP-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
