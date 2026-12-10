//! 1876 TrendingTopics: generated from compose; renders and answers its checks.

use ely_social::{trending_topics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trending_topics().topics(vec!["Eclipse".into()]).categories(vec!["Science".into()]).counts(vec!["12K".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn trending_topics_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOW MORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
