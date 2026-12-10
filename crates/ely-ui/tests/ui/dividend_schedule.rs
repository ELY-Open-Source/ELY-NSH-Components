//! 0406 DividendSchedule: generated from compose; renders and answers its checks.

use ely_finance::{dividend_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dividend_schedule().events(vec!["AAPL $24.00".into()]).dates(vec!["MAY 16".into()]).total("$412").on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn dividend_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL $24.00").unwrap(), "missing {}; on screen: {:?}", "text:AAPL $24.00", app.screen().texts());
    app.press("text:AAPL $24.00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
