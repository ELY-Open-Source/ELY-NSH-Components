//! 0379 PreMarketPanel: generated from compose; renders and answers its checks.

use ely_finance::{pre_market_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_market_panel().sessions(vec![vec!["190.10".into(), "+0.4%".into(), "1.2M".into()], vec!["188.70".into(), "-0.3%".into(), "0.8M".into()]])
    .on_session(move |i: &u32| said.set(format!("session {i}").into()))))
}

#[test]
fn pre_market_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:190.10").unwrap(), "missing {}; on screen: {:?}", "text:190.10", app.screen().texts());
    app.press("text:AFTER-HOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:session 1").unwrap(), "missing {}; on screen: {:?}", "text:said:session 1", app.screen().texts());
    assert!(app.screen().matches("text:188.70").unwrap(), "missing {}; on screen: {:?}", "text:188.70", app.screen().texts());
}
