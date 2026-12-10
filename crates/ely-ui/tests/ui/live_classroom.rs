//! 0950 LiveClassroom: generated from compose; renders and answers its checks.

use ely_education::{live_classroom};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_classroom().title("Algebra 2").names(vec!["Ms Lund".into(), "Omar".into()]).statuses(vec![0, 1]).on_hand(move |b: &bool| said.set(format!("hand {b}").into()))))
}

#[test]
fn live_classroom_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RAISE HAND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hand true").unwrap(), "missing {}; on screen: {:?}", "text:said:hand true", app.screen().texts());
}
