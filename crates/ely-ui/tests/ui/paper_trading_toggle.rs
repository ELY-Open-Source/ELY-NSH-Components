//! 0396 PaperTradingToggle: generated from compose; renders and answers its checks.

use ely_finance::{paper_trading_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(paper_trading_toggle().on_change(move |on: &bool| said.set(format!("live {on}").into()))))
}

#[test]
fn paper_trading_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Paper trading active. Orders execute in simulation with no real capital at risk.").unwrap(), "missing {}; on screen: {:?}", "text:Paper trading active. Orders execute in simulation with no real capital at risk.", app.screen().texts());
    app.press("label:Trading environment").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:live true").unwrap(), "missing {}; on screen: {:?}", "text:said:live true", app.screen().texts());
    assert!(app.screen().matches("text:Live trading active. Orders route to real markets and commit real capital.").unwrap(), "missing {}; on screen: {:?}", "text:Live trading active. Orders route to real markets and commit real capital.", app.screen().texts());
}
