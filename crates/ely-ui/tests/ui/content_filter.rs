//! 1946 ContentFilter: generated from compose; renders and answers its checks.

use ely_social::{content_filter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_filter().topics(vec!["Politics".into(), "Sport".into()]).on_topics(move |v: &Vec<String>| said.set(format!("hide {}", v.join(",")).into())))))
}

#[test]
fn content_filter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hide Sport").unwrap(), "missing {}; on screen: {:?}", "text:said:hide Sport", app.screen().texts());
}
