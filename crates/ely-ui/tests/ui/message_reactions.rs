//! 1855 MessageReactions: generated from compose; renders and answers its checks.

use ely_social::{message_reactions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_reactions().emojis(vec!["👍".into()]).counts(vec![3]).on_react(move |v: &String| said.set(format!("react {v}").into())))))
}

#[test]
fn message_reactions_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/3/ >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:react 👍").unwrap(), "missing {}; on screen: {:?}", "text:said:react 👍", app.screen().texts());
}
