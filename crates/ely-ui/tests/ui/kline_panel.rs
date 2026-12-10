//! 0369 KlinePanel: generated from compose; renders and answers its checks.

use ely_finance::{kline_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kline_panel().candles(vec![vec![1.0, 2.0, 0.5, 1.5]]).volume(vec![10.0]).on_interval(move |i: &u32| said.set(format!("interval {i}").into()))))
}

#[test]
fn kline_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1H").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:interval 2").unwrap(), "missing {}; on screen: {:?}", "text:said:interval 2", app.screen().texts());
}
