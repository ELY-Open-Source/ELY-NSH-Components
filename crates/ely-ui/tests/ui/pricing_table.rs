//! 1102 PricingTable: generated from compose; renders and answers its checks.

use ely_saas::{pricing_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pricing_table().plans(vec!["Team".into(), "Business".into()]).monthly(vec![12.0, 30.0]).yearly(vec![10.0, 25.0]).currency("USD").on_choose(move |e: &ely_saas::PricingTableEvent| { let ely_saas::PricingTableEvent::Choose(p, c) = e; said.set(format!("choose {p} {c}").into()) }))))
}

#[test]
fn pricing_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:YEARLY").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHOOSE PLAN >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1 1", app.screen().texts());
}
