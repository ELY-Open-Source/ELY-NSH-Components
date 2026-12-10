//! 0777 GeofenceEditor: generated from compose; renders and answers its checks.

use ely_logistics::{geofence_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(geofence_editor().name("DEPOT").on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v[3]).into()))))
}

#[test]
fn geofence_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE GEOFENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save DEPOT 500").unwrap(), "missing {}; on screen: {:?}", "text:said:save DEPOT 500", app.screen().texts());
}
