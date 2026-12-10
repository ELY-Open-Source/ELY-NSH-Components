//! 0499 ScheduledTransfers: generated from compose; renders and answers its checks.

use ely_banking::{scheduled_transfers};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scheduled_transfers().value("2026-04-12").rows(vec![vec!["2026-04-01".into(), "Gym".into(), "$40".into()], vec!["2026-04-12".into(), "Rent".into(), "$900".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn scheduled_transfers_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:GYM").unwrap(), "still shows {}; on screen: {:?}", "text:GYM", app.screen().texts());
    app.press("text:RENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
