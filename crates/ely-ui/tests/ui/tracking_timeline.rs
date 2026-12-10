//! 0706 TrackingTimeline: generated from compose; renders and answers its checks.

use ely_logistics::{tracking_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tracking_timeline().events(vec!["PICKED UP".into(), "DELAYED".into()]).times(vec!["09:10".into(), "14:02".into()]).places(vec!["OSLO".into(), "DRAMMEN".into()]).exceptions(vec![1])))
}

#[test]
fn tracking_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PICKED UP").unwrap(), "missing {}; on screen: {:?}", "text:PICKED UP", app.screen().texts());
    app.press("text:EXCEPTIONS ONLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:PICKED UP").unwrap(), "still shows {}; on screen: {:?}", "text:PICKED UP", app.screen().texts());
}
