//! 0400 PositionsTable: generated from compose; renders and answers its checks.

use ely_finance::{positions_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(positions_table().positions(vec![vec!["AAPL".into(), "LONG".into(), "100".into(), "150.00".into(), "189.30".into(), "18,930".into(), "+3,930".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn positions_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18,930").unwrap(), "missing {}; on screen: {:?}", "text:18,930", app.screen().texts());
    app.press("text:18,930").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
