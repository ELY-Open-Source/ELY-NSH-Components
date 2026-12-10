//! 0610 SearchResultsHeader: generated from compose; renders and answers its checks.

use ely_commerce::{search_results_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_results_header().query("lamp").results(42).filters(vec!["OAK".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into()))))
}

#[test]
fn search_results_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LIST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}
