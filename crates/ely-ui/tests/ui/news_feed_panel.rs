//! 0426 NewsFeedPanel: generated from compose; renders and answers its checks.

use ely_finance::{news_feed_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(news_feed_panel().sources(vec!["WIRE".into()]).headlines(vec!["Chipmaker beats".into()]).times(vec!["2M".into()]).on_scope(move |i: &u32| said.set(format!("scope {i}").into()))))
}

#[test]
fn news_feed_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Chipmaker beats").unwrap(), "missing {}; on screen: {:?}", "text:Chipmaker beats", app.screen().texts());
    app.press("text:COMPANY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scope 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scope 1", app.screen().texts());
}
