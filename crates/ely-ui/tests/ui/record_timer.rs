//! 1455 RecordTimer: generated from compose; renders and answers its checks.

use ely_video::{record_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(record_timer().seconds(754).left("1 h 12 min").running(true))))
}

#[test]
fn record_timer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1 h 12 min/").unwrap(), "missing {}; on screen: {:?}", "text:/1 h 12 min/", app.screen().texts());
}
