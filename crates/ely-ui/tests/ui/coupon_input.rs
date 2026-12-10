//! 0632 CouponInput: generated from compose; renders and answers its checks.

use ely_commerce::{coupon_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_input().applied("SPRING10").on_remove(move || said.set("remove".into()))))
}

#[test]
fn coupon_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/SPRING10/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}
