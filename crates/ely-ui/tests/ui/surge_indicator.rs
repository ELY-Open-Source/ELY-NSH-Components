//! 1747 SurgeIndicator: generated from compose; renders and answers its checks.

use ely_travel::{surge_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(surge_indicator().value(1.8).on_notify(move || said.set("notify".into())))))
}

#[test]
fn surge_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOTIFY WHEN LOWER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify").unwrap(), "missing {}; on screen: {:?}", "text:said:notify", app.screen().texts());
}
