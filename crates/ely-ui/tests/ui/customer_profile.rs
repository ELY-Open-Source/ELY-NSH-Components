//! 0695 CustomerProfile: generated from compose; renders and answers its checks.

use ely_commerce::{customer_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_profile().name("ANA").actions(vec!["PLACED NS-1".into()]).kinds(vec!["ORDERS".into()]).times(vec!["APR 2".into()])))
}

#[test]
fn customer_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PLACED NS-1").unwrap(), "missing {}; on screen: {:?}", "text:PLACED NS-1", app.screen().texts());
}
