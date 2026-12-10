//! 0363 TickerTape: generated from compose; renders and answers its checks.

use ely_finance::{ticker_tape};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ticker_tape().quotes(vec!["AAPL 189.30 +1.2%".into(), "MSFT 411.20 -0.4%".into()]).live(true)))
}

#[test]
fn ticker_tape_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Market ticker tape: AAPL 189.30 +1.2%").unwrap(), "missing {}; on screen: {:?}", "label:Market ticker tape: AAPL 189.30 +1.2%", app.screen().texts());
    assert!(app.screen().matches("label:Feed Live").unwrap(), "missing {}; on screen: {:?}", "label:Feed Live", app.screen().texts());
}
