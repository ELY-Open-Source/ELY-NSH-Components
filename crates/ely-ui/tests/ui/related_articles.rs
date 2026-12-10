//! 1963 RelatedArticles: generated from compose; renders and answers its checks.

use ely_media::{related_articles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(related_articles().headlines(vec!["Dams".into(), "Ports".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn related_articles_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PORTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
