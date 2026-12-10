//! 1860 PinnedMessage: generated from compose; renders and answers its checks.

use ely_social::{pinned_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pinned_message().authors(vec!["Ines".into()]).messages(vec!["Rules are in the doc".into()]).on_unpin(move |i: &u32| said.set(format!("unpin {i}").into())))))
}

#[test]
fn pinned_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Unpin message").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unpin 0").unwrap(), "missing {}; on screen: {:?}", "text:said:unpin 0", app.screen().texts());
}
