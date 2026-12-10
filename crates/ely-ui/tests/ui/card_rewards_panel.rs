//! 0522 CardRewardsPanel: generated from compose; renders and answers its checks.

use ely_banking::{card_rewards_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(card_rewards_panel().points(500).next(1000).options(vec!["MILES".into(), "CASH".into()]).on_redeem(move |i: &u32| said.set(format!("redeem {i}").into())))))
}

#[test]
fn card_rewards_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CASH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REDEEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redeem 1").unwrap(), "missing {}; on screen: {:?}", "text:said:redeem 1", app.screen().texts());
}
