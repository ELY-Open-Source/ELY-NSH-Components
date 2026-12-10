//! 0792 DriverEarnings: generated from compose; renders and answers its checks.

use ely_logistics::{driver_earnings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_earnings().today("1 240 NOK").split(vec!["980".into(), "160".into(), "100".into()]).on_cash_out(move || said.set("cash".into()))))
}

#[test]
fn driver_earnings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1 240 NOK").unwrap(), "missing {}; on screen: {:?}", "text:1 240 NOK", app.screen().texts());
    app.press("text:CASH OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cash").unwrap(), "missing {}; on screen: {:?}", "text:said:cash", app.screen().texts());
}
