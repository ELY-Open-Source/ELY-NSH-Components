//! 2536 ConversationSidebar: generated from compose; renders and answers its checks.

use ely_ai::{conversation_sidebar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conversation_sidebar().rows(vec!["Trip plan".into(), "Tax memo".into()]).counts(vec![1, 1, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn conversation_sidebar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Tax memo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
