//! 0515 CardFreezeToggle: generated from compose; renders and answers its checks.

use ely_banking::{card_freeze_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_freeze_toggle().card("DEBIT").on_change(move |v: &bool| said.set(format!("frozen {v}").into()))))
}

#[test]
fn card_freeze_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CARD ACTIVE").unwrap(), "missing {}; on screen: {:?}", "text:CARD ACTIVE", app.screen().texts());
    app.press("label:Card lock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frozen true").unwrap(), "missing {}; on screen: {:?}", "text:said:frozen true", app.screen().texts());
    assert!(app.screen().matches("text:CARD FROZEN").unwrap(), "missing {}; on screen: {:?}", "text:CARD FROZEN", app.screen().texts());
}
