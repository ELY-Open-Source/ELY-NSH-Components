//! 1863 PostComposer: generated from compose; renders and answers its checks.

use ely_social::{post_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_composer().author("Mara").max(280).audiences(vec!["All".into(), "Friends".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn post_composer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Add emoji").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 2", app.screen().texts());
}
