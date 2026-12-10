//! 0667 CouponCenter: generated from compose; renders and answers its checks.

use ely_commerce::{coupon_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_center().values(vec!["$10 OFF".into(), "FREE SHIP".into()]).conditions(vec!["ON $50+".into(), "ANY".into()]).kinds(vec![1, 3]).on_claim(move |i: &u32| said.set(format!("claim {i}").into()))))
}

#[test]
fn coupon_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHIPPING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:$10 OFF").unwrap(), "still shows {}; on screen: {:?}", "text:$10 OFF", app.screen().texts());
    app.press("text:CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim 1").unwrap(), "missing {}; on screen: {:?}", "text:said:claim 1", app.screen().texts());
}
