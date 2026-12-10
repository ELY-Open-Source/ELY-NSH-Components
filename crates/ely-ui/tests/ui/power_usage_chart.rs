//! 1559 PowerUsageChart: generated from compose; renders and answers its checks.

use ely_home::{power_usage_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_usage_chart().on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn power_usage_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}
