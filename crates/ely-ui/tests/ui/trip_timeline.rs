//! 0767 TripTimeline: generated from compose; renders and answers its checks.

use ely_logistics::{trip_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trip_timeline().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00 / 08:02".into(), "08:40".into()]).at(1).driven(0.5).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn trip_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEPOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 0", app.screen().texts());
}
