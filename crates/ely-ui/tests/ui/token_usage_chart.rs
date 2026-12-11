//! 2595 TokenUsageChart: generated from compose; renders and answers its checks.

use ely_ai::{token_usage_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(token_usage_chart().days(vec!["Mon".into()]).input(vec![120.0]).output(vec![30.0]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn token_usage_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:150").unwrap(), "missing {}; on screen: {:?}", "text:150", app.screen().texts());
    app.press("text:30 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}
