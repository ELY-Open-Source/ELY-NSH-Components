//! 2494 EvidenceLog: generated from compose; renders and answers its checks.

use ely_gov::{evidence_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evidence_log().rows(vec![vec!["EV-0091".into(), "Knife".into()], vec!["EV-0092".into(), "Phone".into()]]).on_transfer(move |i: &u32| said.set(format!("transfer {i}").into())))))
}

#[test]
fn evidence_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Phone$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG TRANSFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:transfer 1").unwrap(), "missing {}; on screen: {:?}", "text:said:transfer 1", app.screen().texts());
}
