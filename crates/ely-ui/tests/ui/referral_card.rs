//! 0849 ReferralCard: generated from compose; renders and answers its checks.

use ely_medical::{referral_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_card().specialty("DERMATOLOGY").clinic("Bergen Skin Clinic").reason("Mole check").expires("2027-03-01").on_book(move || said.set("book".into()))))
}

#[test]
fn referral_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bergen Skin Clinic").unwrap(), "missing {}; on screen: {:?}", "text:Bergen Skin Clinic", app.screen().texts());
    app.press("text:BOOK REFERRAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}
