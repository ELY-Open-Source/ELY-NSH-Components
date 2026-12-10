//! 0712 ContainerTracker: generated from compose; renders and answers its checks.

use ely_logistics::{container_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(container_tracker().number("MSCU1234567").vessel("NORD STAR").ports(vec!["ROTTERDAM".into(), "OSLO".into()]).times(vec!["APR 2".into(), "APR 9".into()]).leg(0).on_select(move |i: &u32| said.set(format!("port {i}").into()))))
}

#[test]
fn container_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OSLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:port 1").unwrap(), "missing {}; on screen: {:?}", "text:said:port 1", app.screen().texts());
}
