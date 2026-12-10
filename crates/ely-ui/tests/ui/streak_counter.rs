//! 1028 StreakCounter: generated from compose; renders and answers its checks.

use ely_education::{streak_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(streak_counter().days(12).best(30).week(vec![0, 1]).freezes(2).on_freeze(move || said.set("freeze".into()))))
}

#[test]
fn streak_counter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FREEZE (2)").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:freeze").unwrap(), "missing {}; on screen: {:?}", "text:said:freeze", app.screen().texts());
}
