//! 1957 ArticleHeader: generated from compose; renders and answers its checks.

use ely_nsh_media::{article_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_header().section("World").headline("Tides rise").on_section(move || said.set("section".into())))))
}

#[test]
fn article_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WORLD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:section").unwrap(), "missing {}; on screen: {:?}", "text:said:section", app.screen().texts());
}
