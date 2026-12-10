//! 0774 DetentionTimer: generated from compose; renders and answers its checks.

use ely_logistics::{detention_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(detention_timer().minutes(180.0).free(120.0).rate(60.0).currency("EUR").on_bill(move |c: &f64| said.set(format!("bill {c}").into()))))
}

#[test]
fn detention_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Accrued fee 60.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Accrued fee 60.00 EUR", app.screen().texts());
    app.press("text:LOG DETENTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bill 60").unwrap(), "missing {}; on screen: {:?}", "text:said:bill 60", app.screen().texts());
}
