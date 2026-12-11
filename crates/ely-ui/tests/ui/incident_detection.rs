//! 2474 IncidentDetection: generated from compose; renders and answers its checks.

use ely_gov::{incident_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_detection().kinds(vec!["Stalled car".into()]).places(vec!["Ring Rd km 4".into()]).times(vec!["08:12".into()]).confidence(vec![91.0]).on_confirm(move |i: &u32| said.set(format!("confirm {i}").into())))))
}

#[test]
fn incident_detection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Stalled car$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Stalled car$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^91%$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^91%$/i", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm 0").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm 0", app.screen().texts());
}
