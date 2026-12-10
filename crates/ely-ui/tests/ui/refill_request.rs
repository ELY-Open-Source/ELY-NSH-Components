//! 0897 RefillRequest: generated from compose; renders and answers its checks.

use ely_medical::{RefillRequestEvent, refill_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refill_request().medicines(vec!["Metformin".into()]).pharmacies(vec!["Apotek 1".into()]).on_send(move |e: &RefillRequestEvent| { let RefillRequestEvent::Send(m, _, _) = e; said.set(format!("send {}", m.len()).into()) })))
}

#[test]
fn refill_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:METFORMIN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1", app.screen().texts());
}
