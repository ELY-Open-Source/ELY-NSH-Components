//! 1072 GettingStartedCard: generated from compose; renders and answers its checks.

use ely_saas::{getting_started_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(getting_started_card().steps(vec!["Install".into(), "Invite".into()]).current(1).on_dismiss(move || said.set("dismiss".into()))))
}

#[test]
fn getting_started_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DISMISS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dismiss").unwrap(), "missing {}; on screen: {:?}", "text:said:dismiss", app.screen().texts());
}
