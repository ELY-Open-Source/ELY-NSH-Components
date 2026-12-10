//! 1965 BreakingNewsBar: generated from compose; renders and answers its checks.

use ely_media::{breaking_news_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(breaking_news_bar().headline("Bridge shut").time("09:41").on_read(move || said.set("read".into())))))
}

#[test]
fn breaking_news_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:READ NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:read").unwrap(), "missing {}; on screen: {:?}", "text:said:read", app.screen().texts());
}
