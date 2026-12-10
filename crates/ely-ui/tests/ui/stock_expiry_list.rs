//! 0906 StockExpiryList: generated from compose; renders and answers its checks.

use ely_medical::{stock_expiry_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_expiry_list().months(vec!["JAN".into()]).counts(vec![4.0]).rows(vec![vec!["Insulin".into(), "L-22".into(), "2027-01-10".into(), "4".into(), "31".into()]])))
}

#[test]
fn stock_expiry_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:L-22").unwrap(), "still shows {}; on screen: {:?}", "text:L-22", app.screen().texts());
    app.press("text:60 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:L-22").unwrap(), "missing {}; on screen: {:?}", "text:L-22", app.screen().texts());
}
