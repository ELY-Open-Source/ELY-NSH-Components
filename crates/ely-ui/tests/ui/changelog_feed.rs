//! 1141 ChangelogFeed: generated from compose; renders and answers its checks.

use ely_saas::{changelog_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(changelog_feed().titles(vec!["Dark mode".into(), "Faster export".into()]).dates(vec!["2 Dec".into(), "1 Dec".into()]).kinds(vec![0, 1]).on_subscribe(move || said.set("sub".into())))))
}

#[test]
fn changelog_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IMPROVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Dark mode").unwrap(), "still shows {}; on screen: {:?}", "text:Dark mode", app.screen().texts());
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub").unwrap(), "missing {}; on screen: {:?}", "text:said:sub", app.screen().texts());
}
