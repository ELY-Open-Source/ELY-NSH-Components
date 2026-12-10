//! 1029 XpProgress: generated from compose; renders and answers its checks.

use ely_education::{xp_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(xp_progress().level(7).xp(340.0).next(500.0).gains(vec!["+40".into()]).reasons(vec!["Quiz: Fractions".into()])))
}

#[test]
fn xp_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Quiz: Fractions").unwrap(), "missing {}; on screen: {:?}", "text:Quiz: Fractions", app.screen().texts());
}
