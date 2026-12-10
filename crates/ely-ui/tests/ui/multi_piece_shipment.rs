//! 0713 MultiPieceShipment: generated from compose; renders and answers its checks.

use ely_logistics::{multi_piece_shipment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_piece_shipment().rows(vec![vec!["1/2".into(), "4 KG".into(), "DELIVERED".into()], vec!["2/2".into(), "6 KG".into(), "IN TRANSIT".into()]]).delivered(1).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn multi_piece_shipment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2/2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
