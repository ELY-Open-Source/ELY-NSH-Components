//! 0701 ReturnsQueue: generated from compose; renders and answers its checks.

use ely_commerce::{ReturnsQueueEvent, returns_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_queue().rows(vec![vec!["RT-1".into(), "NS-1".into(), "LAMP".into(), "BROKEN".into()]]).notes(vec!["ARRIVED CRACKED".into()]).on_decide(move |e: &ReturnsQueueEvent| if let ReturnsQueueEvent::Decide(i, a) = e { said.set(format!("decide {i} {a}").into()) })))
}

#[test]
fn returns_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RT-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ARRIVED CRACKED").unwrap(), "missing {}; on screen: {:?}", "text:ARRIVED CRACKED", app.screen().texts());
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 0 true", app.screen().texts());
}
