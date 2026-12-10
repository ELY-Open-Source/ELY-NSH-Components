//! 0670 MembershipTierCard: generated from compose; renders and answers its checks.

use ely_commerce::{membership_tier_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(membership_tier_card().tiers(vec!["BRONZE".into(), "SILVER".into()]).value(1).progress(0.4).perks(vec!["FREE RETURNS".into()])))
}

#[test]
fn membership_tier_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FREE RETURNS").unwrap(), "missing {}; on screen: {:?}", "text:FREE RETURNS", app.screen().texts());
}
