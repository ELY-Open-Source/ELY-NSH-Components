//! 2163 RefundEligibility: generated from compose; renders and answers its checks.

use ely_game::{refund_eligibility};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(refund_eligibility().item("Cape").days(3).played(0.5).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn refund_eligibility_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ELIGIBLE FOR REFUND").unwrap(), "missing {}; on screen: {:?}", "text:ELIGIBLE FOR REFUND", app.screen().texts());
    app.press("text:REQUEST REFUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ask 0", app.screen().texts());
}
