//! 1843 ChatList: generated from compose; renders and answers its checks.

use ely_social::{chat_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_list().names(vec!["Mara".into(), "Theo".into()]).previews(vec!["See you".into(), "Done".into()]).times(vec!["09:12".into(), "08:40".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn chat_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:New chat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:compose").unwrap(), "missing {}; on screen: {:?}", "text:said:compose", app.screen().texts());
}
