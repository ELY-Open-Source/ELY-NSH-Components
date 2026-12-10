//! 0376 FxRateBoard: generated from compose; renders and answers its checks.

use ely_finance::{fx_rate_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fx_rate_board().pairs(vec!["EUR/USD".into()]).rates(vec![vec!["1.0841".into(), "1.0843".into()]]).rising(vec![0])))
}

#[test]
fn fx_rate_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EUR/USD").unwrap(), "missing {}; on screen: {:?}", "text:EUR/USD", app.screen().texts());
    assert!(app.screen().matches("label:Bid rate 1.0841").unwrap(), "missing {}; on screen: {:?}", "label:Bid rate 1.0841", app.screen().texts());
}
