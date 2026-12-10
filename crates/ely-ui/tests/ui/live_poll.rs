//! 0953 LivePoll: generated from compose; renders and answers its checks.

use ely_education::{live_poll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_poll().question("Best first step?").options(vec!["Graph it".into(), "Factor".into()]).votes(vec![3.0, 5.0]).on_vote(move |i: &u32| said.set(format!("vote {i}").into()))))
}

#[test]
fn live_poll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FACTOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:VOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:vote 1").unwrap(), "missing {}; on screen: {:?}", "text:said:vote 1", app.screen().texts());
}
