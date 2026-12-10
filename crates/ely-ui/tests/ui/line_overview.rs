//! 2196 LineOverview: generated from compose; renders and answers its checks.

use ely_industry::{line_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_overview().name("Line 3").shift("B").figures(vec!["1,204".into(), "81%".into(), "38/min".into()]).stations(vec!["Press".into(), "Weld".into()]).states(vec!["Running".into(), "Blocked".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_overview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/81%/i").unwrap(), "missing {}; on screen: {:?}", "text:/81%/i", app.screen().texts());
    app.press("text:/^Weld$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
