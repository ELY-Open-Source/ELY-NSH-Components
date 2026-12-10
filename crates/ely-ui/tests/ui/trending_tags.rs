//! 0619 TrendingTags: generated from compose; renders and answers its checks.

use ely_commerce::{trending_tags};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trending_tags().tags(vec!["LINEN".into(), "RATTAN".into()]).rising(vec![1]).on_pick(move |i: &u32| said.set(format!("tag {i}").into()))))
}

#[test]
fn trending_tags_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RATTAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tag 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tag 1", app.screen().texts());
}
