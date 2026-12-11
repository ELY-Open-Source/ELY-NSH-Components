//! 2315 CrewLocations: generated from compose; renders and answers its checks.

use ely_energy::{crew_locations};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crew_locations().crews(vec!["Crew 7".into()]).statuses(vec![1]).places(vec!["Elm St".into()]).jobs(vec!["OT-4471".into()]).etas(vec!["12 min".into()]).on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn crew_locations_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Elm St").unwrap(), "missing {}; on screen: {:?}", "text:Elm St", app.screen().texts());
    app.press("text:12 min").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0", app.screen().texts());
}
