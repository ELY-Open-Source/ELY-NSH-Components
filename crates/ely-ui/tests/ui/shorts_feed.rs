//! 1986 ShortsFeed: generated from compose; renders and answers its checks.

use ely_media::{shorts_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shorts_feed().srcs(vec!["a.mp4".into(), "b.mp4".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into())))))
}

#[test]
fn shorts_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next short").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 1").unwrap(), "missing {}; on screen: {:?}", "text:said:page 1", app.screen().texts());
}
