//! 0378 MarketStatusBadge: generated from compose; renders and answers its checks.

use ely_finance::{market_status_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_status_badge().market("NYSE").open(true)))
}

#[test]
fn market_status_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NYSE").unwrap(), "missing {}; on screen: {:?}", "text:NYSE", app.screen().texts());
    assert!(app.screen().matches("text:OPEN").unwrap(), "missing {}; on screen: {:?}", "text:OPEN", app.screen().texts());
}
