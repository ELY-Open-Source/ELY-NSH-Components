//! 0519 CardControlsList: generated from compose; renders and answers its checks.

use ely_banking::{card_controls_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_controls_list().on(vec![0]).on_change(move |e: &ely_banking::CardControlsListEvent| { let ely_banking::CardControlsListEvent::Change(i, v) = e; said.set(format!("switch {i} {v}").into()) })))
}

#[test]
fn card_controls_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Online").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:switch 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:switch 1 true", app.screen().texts());
}
