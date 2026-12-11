//! 2410 RightOfWayPatrol: generated from compose; renders and answers its checks.

use ely_energy::{RightOfWayPatrolEvent, right_of_way_patrol};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(right_of_way_patrol().on_file(move |e: &RightOfWayPatrolEvent| { let RightOfWayPatrolEvent::File(f, _) = e; said.set(format!("file {}", f.len()).into()) }))))
}

#[test]
fn right_of_way_patrol_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Encroachment").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:FILE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}
