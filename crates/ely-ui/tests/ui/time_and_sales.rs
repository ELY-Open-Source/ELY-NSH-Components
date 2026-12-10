//! 0367 TimeAndSales: generated from compose; renders and answers its checks.

use ely_finance::{time_and_sales};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(time_and_sales().block(1000.0).prints(vec![
    vec!["09:30:01".into(), "189.30".into(), "200".into(), "B".into()],
    vec!["09:30:02".into(), "189.31".into(), "5,000".into(), "S".into()],
])))
}

#[test]
fn time_and_sales_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:30:01").unwrap(), "missing {}; on screen: {:?}", "text:09:30:01", app.screen().texts());
    app.press("label:Blocks only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:09:30:01").unwrap(), "still shows {}; on screen: {:?}", "text:09:30:01", app.screen().texts());
    assert!(app.screen().matches("text:09:30:02").unwrap(), "missing {}; on screen: {:?}", "text:09:30:02", app.screen().texts());
}
