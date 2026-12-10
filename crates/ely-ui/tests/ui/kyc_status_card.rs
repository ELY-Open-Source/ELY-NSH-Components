//! 0444 KycStatusCard: generated from compose; renders and answers its checks.

use ely_finance::{kyc_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kyc_status_card().value(1).on_continue(move || said.set("continue".into()))))
}

#[test]
fn kyc_status_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:continue").unwrap(), "missing {}; on screen: {:?}", "text:said:continue", app.screen().texts());
}
