//! 0450 RiskDisclosureSheet: generated from compose; renders and answers its checks.

use ely_finance::{risk_disclosure_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(risk_disclosure_sheet().sections(vec!["LEVERAGE".into()]).bodies(vec!["Losses can exceed deposits.".into()]).on_acknowledge(move || said.set("ack".into()))))
}

#[test]
fn risk_disclosure_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:I have read these risks").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}
