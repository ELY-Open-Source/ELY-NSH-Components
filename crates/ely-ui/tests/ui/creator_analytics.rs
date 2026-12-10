//! 2022 CreatorAnalytics: generated from compose; renders and answers its checks.

use ely_media::{creator_analytics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(creator_analytics().values(vec!["12K".into()]).on_span(move |i: &u32| said.set(format!("span {i}").into())))))
}

#[test]
fn creator_analytics_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:span 2").unwrap(), "missing {}; on screen: {:?}", "text:said:span 2", app.screen().texts());
}
