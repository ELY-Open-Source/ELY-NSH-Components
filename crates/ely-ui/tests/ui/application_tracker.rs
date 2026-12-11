//! 2418 ApplicationTracker: generated from compose; renders and answers its checks.

use ely_gov::{application_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(application_tracker().case("GZ-2026-0412").stages(vec!["Received".into(), "Review".into()]).times(vec!["Dec 2".into(), "Dec 4".into()]).current(1).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn application_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^GZ-2026-0412$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^GZ-2026-0412$/i", app.screen().texts());
    app.press("text:/^Received$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
