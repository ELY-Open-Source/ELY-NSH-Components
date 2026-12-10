//! 1865 PollPost: generated from compose; renders and answers its checks.

use ely_social::{poll_post};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(poll_post().question("Lunch?").options(vec!["Noodles".into(), "Tacos".into()]).votes(vec![3, 5]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn poll_post_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TACOS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:vote 1").unwrap(), "missing {}; on screen: {:?}", "text:said:vote 1", app.screen().texts());
}
