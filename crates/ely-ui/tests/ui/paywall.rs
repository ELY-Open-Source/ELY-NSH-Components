//! 1971 Paywall: generated from compose; renders and answers its checks.

use ely_media::{paywall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(paywall().left(0).price("5 EUR").on_subscribe(move || said.set("subscribe".into())))))
}

#[test]
fn paywall_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:subscribe").unwrap(), "missing {}; on screen: {:?}", "text:said:subscribe", app.screen().texts());
}
