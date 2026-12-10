//! 1964 TopStories: generated from compose; renders and answers its checks.

use ely_media::{top_stories};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(top_stories().headlines(vec!["Lead".into(), "Second".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn top_stories_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:READ STORY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
