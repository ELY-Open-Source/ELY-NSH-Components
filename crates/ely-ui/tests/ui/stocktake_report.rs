//! 0759 StocktakeReport: generated from compose; renders and answers its checks.

use ely_logistics::{stocktake_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stocktake_report().values(vec!["1240".into(), "-36".into(), "-412 EUR".into()]).accuracy(98.2).rows(vec![vec!["LP-1".into(), "40".into(), "36".into(), "-4".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn stocktake_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LP-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
