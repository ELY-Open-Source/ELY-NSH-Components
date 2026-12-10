//! 2280 SteamBalance: generated from compose; renders and answers its checks.

use ely_industry::{steam_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(steam_balance().nodes(vec!["B-1".into(), "HP header".into()]).links(vec![vec![0.0, 1.0, 42.0]]).pressure("41.8").figures(vec!["42 t/h".into(), "39 t/h".into(), "3 t/h".into()]))))
}

#[test]
fn steam_balance_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^3 t/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^3 t/h$/i", app.screen().texts());
    assert!(app.screen().matches("text:VENTED").unwrap(), "missing {}; on screen: {:?}", "text:VENTED", app.screen().texts());
}
