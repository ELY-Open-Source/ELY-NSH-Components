//! 2572 RetrievalDebugger: generated from compose; renders and answers its checks.

use ely_ai::{retrieval_debugger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(retrieval_debugger().query("refund window").chunks(vec!["Refunds take 5 days".into()]).scores(vec![0.82]).threshold(0.5))))
}

#[test]
fn retrieval_debugger_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.82").unwrap(), "missing {}; on screen: {:?}", "text:0.82", app.screen().texts());
    assert!(app.screen().matches("text:Refunds take 5 days").unwrap(), "missing {}; on screen: {:?}", "text:Refunds take 5 days", app.screen().texts());
}
