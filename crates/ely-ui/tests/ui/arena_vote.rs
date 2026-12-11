//! 2601 ArenaVote: generated from compose; renders and answers its checks.

use ely_ai::{arena_vote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arena_vote().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).models(vec!["Atlas".into(), "Lumen".into()]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn arena_vote_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:vote 0").unwrap(), "missing {}; on screen: {:?}", "text:said:vote 0", app.screen().texts());
    assert!(app.screen().matches("text:/^Lumen$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Lumen$/i", app.screen().texts());
}
