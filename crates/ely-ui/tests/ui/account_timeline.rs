//! 1154 AccountTimeline: generated from compose; renders and answers its checks.

use ely_saas::{account_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(account_timeline().kinds(vec!["Billing".into(), "Support".into()]).events(vec!["Upgraded".into(), "Ticket opened".into()]).times(vec!["2 Dec".into(), "1 Dec".into()]).members(vec![0, 1]).on_select(move |i: &u32| said.set(format!("ev {i}").into())))))
}

#[test]
fn account_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BILLING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/upgraded/i").unwrap(), "still shows {}; on screen: {:?}", "text:/upgraded/i", app.screen().texts());
    app.press("text:/ticket opened/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ev 1").unwrap(), "missing {}; on screen: {:?}", "text:said:ev 1", app.screen().texts());
}
