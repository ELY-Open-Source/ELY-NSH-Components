//! 1966 LiveBlog: generated from compose; renders and answers its checks.

use ely_media::{live_blog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_blog().updates(vec!["Rain".into()]).times(vec!["10:02".into()]).waiting(3).on_reveal(move || said.set("reveal".into())))))
}

#[test]
fn live_blog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/3/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reveal").unwrap(), "missing {}; on screen: {:?}", "text:said:reveal", app.screen().texts());
}
