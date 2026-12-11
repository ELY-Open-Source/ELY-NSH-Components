//! 2582 WebSearchResults: generated from compose; renders and answers its checks.

use ely_ai::{web_search_results};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(web_search_results().query("rail fares").titles(vec!["Fares 2026".into()]).urls(vec![String::new().into()]).snippets(vec!["Rail fares rise".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn web_search_results_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Fares 2026$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
