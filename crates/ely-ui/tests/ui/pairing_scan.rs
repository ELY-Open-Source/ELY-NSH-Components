//! 1597 PairingScan: generated from compose; renders and answers its checks.

use ely_home::{pairing_scan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pairing_scan().on_search(move |v: &bool| said.set(format!("search {v}").into())))))
}

#[test]
fn pairing_scan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO DEVICES FOUND YET.").unwrap(), "missing {}; on screen: {:?}", "text:NO DEVICES FOUND YET.", app.screen().texts());
    app.press("text:SCAN AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search true").unwrap(), "missing {}; on screen: {:?}", "text:said:search true", app.screen().texts());
}
