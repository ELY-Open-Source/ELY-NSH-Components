//! 1830 CurrencyConverter: generated from compose; renders and answers its checks.

use ely_travel::{currency_converter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(currency_converter().currencies(vec!["GBP".into(), "EUR".into()]).rates(vec![1.0, 1.17]).amount(10.0))))
}

#[test]
fn currency_converter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1\\.1700/").unwrap(), "missing {}; on screen: {:?}", "text:/1\\.1700/", app.screen().texts());
}
