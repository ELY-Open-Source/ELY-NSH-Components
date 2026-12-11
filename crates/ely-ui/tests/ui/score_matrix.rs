//! 2590 ScoreMatrix: generated from compose; renders and answers its checks.

use ely_ai::{score_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(score_matrix().models(vec!["Atlas".into(), "Lumen".into()]).evals(vec!["Math".into()]).values(vec![vec![81.0], vec![74.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn score_matrix_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lumen$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
