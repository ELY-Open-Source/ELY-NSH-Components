//! 1841 TripStats: generated from compose; renders and answers its checks.

use ely_travel::{trip_stats};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_stats().figures(vec!["14".into()]))))
}

#[test]
fn trip_stats_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^14$/").unwrap(), "missing {}; on screen: {:?}", "text:/^14$/", app.screen().texts());
}
