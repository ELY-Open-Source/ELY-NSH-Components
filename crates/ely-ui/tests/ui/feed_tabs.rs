//! 1877 FeedTabs: generated from compose; renders and answers its checks.

use ely_social::{feed_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feed_tabs().tabs(vec!["For you".into(), "Following".into()]).on_tune(move || said.set("tune".into())))))
}

#[test]
fn feed_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Feed preferences").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tune").unwrap(), "missing {}; on screen: {:?}", "text:said:tune", app.screen().texts());
}
