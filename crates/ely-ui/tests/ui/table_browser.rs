//! 1226 TableBrowser: generated from compose; renders and answers its checks.

use ely_devtools::{table_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(table_browser().tables(vec!["users".into(), "orders".into()]).counts(vec![120, 40]).columns(vec!["id".into(), "email".into()]).rows(vec![vec!["1".into(), "a@b.c".into()]]).on_table(move |i: &u32| said.set(format!("table {i}").into())))))
}

#[test]
fn table_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ORDERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:table 1").unwrap(), "missing {}; on screen: {:?}", "text:said:table 1", app.screen().texts());
}
