//! 0669 LoyaltyPointsCard: generated from compose; renders and answers its checks.

use ely_commerce::{loyalty_points_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loyalty_points_card().points(1200.0).goal(1000.0).on_redeem(move || said.set("redeem".into()))))
}

#[test]
fn loyalty_points_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1200").unwrap(), "missing {}; on screen: {:?}", "text:1200", app.screen().texts());
    app.press("text:REDEEM POINTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redeem").unwrap(), "missing {}; on screen: {:?}", "text:said:redeem", app.screen().texts());
}
