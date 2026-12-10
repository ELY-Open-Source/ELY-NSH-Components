//! 0624 PersonalizedFeed: generated from compose; renders and answers its checks.

use ely_commerce::{personalized_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(personalized_feed().names(vec!["LAMP".into()]).reasons(vec!["LIKE YOUR DESK".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into()))))
}

#[test]
fn personalized_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LIKE YOUR DESK").unwrap(), "missing {}; on screen: {:?}", "text:LIKE YOUR DESK", app.screen().texts());
    app.press("text:SAVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 2", app.screen().texts());
}
