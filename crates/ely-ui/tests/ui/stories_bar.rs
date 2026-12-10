//! 1872 StoriesBar: generated from compose; renders and answers its checks.

use ely_social::{stories_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stories_bar().names(vec!["Mara".into(), "Theo".into()]).unseen(vec![1]).on_open(move |i: &u32| said.set(format!("story {i}").into())))))
}

#[test]
fn stories_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:THEO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:story 1").unwrap(), "missing {}; on screen: {:?}", "text:said:story 1", app.screen().texts());
}
