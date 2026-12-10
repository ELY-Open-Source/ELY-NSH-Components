//! 0446 TradeSurveillanceList: generated from compose; renders and answers its checks.

use ely_finance::{trade_surveillance_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_surveillance_list().alerts(vec![vec!["10:02".into(), "T-17".into(), "XYZ".into(), "WASH".into(), "0.92".into()]]).open(4)))
}

#[test]
fn trade_surveillance_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:T-17").unwrap(), "missing {}; on screen: {:?}", "text:T-17", app.screen().texts());
}
