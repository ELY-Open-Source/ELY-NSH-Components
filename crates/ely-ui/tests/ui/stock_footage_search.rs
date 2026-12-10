//! 1441 StockFootageSearch: generated from compose; renders and answers its checks.

use ely_video::{stock_footage_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stock_footage_search().recent(vec!["storm sea".into()]).results(vec!["a.png".into()]).captions(vec!["Waves 0:14".into()]))))
}

#[test]
fn stock_footage_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/waves 0:14/i").unwrap(), "missing {}; on screen: {:?}", "text:/waves 0:14/i", app.screen().texts());
}
