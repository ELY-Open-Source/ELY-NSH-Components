//! 2374 CapacityAuction: generated from compose; renders and answers its checks.

use ely_energy::{capacity_auction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_auction().round(1).offer(240.0).on_offer(move |v: &f64| said.set(format!("offer {v}").into())))))
}

#[test]
fn capacity_auction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT OFFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offer 240").unwrap(), "missing {}; on screen: {:?}", "text:said:offer 240", app.screen().texts());
}
