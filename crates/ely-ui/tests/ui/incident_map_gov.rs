//! 2452 IncidentMapGov: generated from compose; renders and answers its checks.

use ely_gov::{incident_map_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_map_gov().kinds(vec!["Fire".into()]).points(vec![vec![0.0, 1.0, 2.0, 3.0]]).rows(vec![vec!["Warehouse fire".into(), "Dock 4".into()]]).on_select(move |i: &u32| said.set(format!("incident {i}").into())))))
}

#[test]
fn incident_map_gov_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Warehouse fire$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:incident 0").unwrap(), "missing {}; on screen: {:?}", "text:said:incident 0", app.screen().texts());
}
