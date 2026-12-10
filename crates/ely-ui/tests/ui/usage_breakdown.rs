//! 1112 UsageBreakdown: generated from compose; renders and answers its checks.

use ely_saas::{usage_breakdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_breakdown().items(vec!["Seats".into(), "Storage".into()]).values(vec![300.0, 100.0]).currency("USD").on_select(move |i: &u32| said.set(format!("line {i}").into()))))
}

#[test]
fn usage_breakdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:25%").unwrap(), "missing {}; on screen: {:?}", "text:25%", app.screen().texts());
    app.press("text:Storage").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 1").unwrap(), "missing {}; on screen: {:?}", "text:said:line 1", app.screen().texts());
}
