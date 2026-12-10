//! 1065 DateRangeBar: generated from compose; renders and answers its checks.

use ely_saas::{date_range_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(date_range_bar().value("2026-12-01/2026-12-07").on_preset(move |i: &u32| said.set(format!("preset {i}").into()))))
}

#[test]
fn date_range_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:preset 2").unwrap(), "missing {}; on screen: {:?}", "text:said:preset 2", app.screen().texts());
}
