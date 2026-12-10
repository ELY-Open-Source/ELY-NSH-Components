//! 0403 EquityCurve: generated from compose; renders and answers its checks.

use ely_finance::{equity_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(equity_curve().equity(vec![100.0, 110.0]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn equity_curve_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total return +10.00 %").unwrap(), "missing {}; on screen: {:?}", "label:Total return +10.00 %", app.screen().texts());
    app.press("text:6M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 2").unwrap(), "missing {}; on screen: {:?}", "text:said:period 2", app.screen().texts());
}
