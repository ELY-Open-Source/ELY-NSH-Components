//! 2360 PositionLedger: generated from compose; renders and answers its checks.

use ely_energy::{position_ledger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(position_ledger().rows(vec![vec!["Base Q1".into(), "+25 MW".into(), "54,600 MWh".into(), "€4.1M".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn position_ledger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Base Q1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
