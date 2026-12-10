//! 0741 StockLevelTable: generated from compose; renders and answers its checks.

use ely_logistics::{stock_level_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_level_table().rows(vec![vec!["LP-1".into(), "OAK LAMP".into(), "40".into(), "10".into()], vec!["RG-2".into(), "SORA RUG".into(), "0".into(), "5".into()]]).levels(vec![0, 2])))
}

#[test]
fn stock_level_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OAK LAMP").unwrap(), "missing {}; on screen: {:?}", "text:OAK LAMP", app.screen().texts());
    app.press("text:OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:OAK LAMP").unwrap(), "still shows {}; on screen: {:?}", "text:OAK LAMP", app.screen().texts());
}
