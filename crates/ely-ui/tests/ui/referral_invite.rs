//! 0671 ReferralInvite: generated from compose; renders and answers its checks.

use ely_commerce::{referral_invite};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_invite().code("ANA-7Q2").link("nord.example/r/ana").joined(4)))
}

#[test]
fn referral_invite_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA-7Q2").unwrap(), "missing {}; on screen: {:?}", "text:ANA-7Q2", app.screen().texts());
}
