//! 1583 GeofenceTrigger: generated from compose; renders and answers its checks.

use ely_home::{geofence_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(geofence_trigger().radius(300.0).on_when(move |i: &u32| said.set(format!("when {i}").into())))))
}

#[test]
fn geofence_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:when 1").unwrap(), "missing {}; on screen: {:?}", "text:said:when 1", app.screen().texts());
}
