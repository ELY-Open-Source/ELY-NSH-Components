//! 2176 BalanceSpreadsheet: generated from compose; renders and answers its checks.

use ely_game::{balance_spreadsheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balance_spreadsheet().columns(vec!["XP".into()]).rows(vec![vec!["100".into()], vec!["=A1*2".into()]]).curve(vec![100.0, 200.0]))))
}

#[test]
fn balance_spreadsheet_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:200").unwrap(), "missing {}; on screen: {:?}", "text:200", app.screen().texts());
    assert!(app.screen().matches("label:Progression curve").unwrap(), "missing {}; on screen: {:?}", "label:Progression curve", app.screen().texts());
}
