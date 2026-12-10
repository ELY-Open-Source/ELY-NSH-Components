//! 1839 TripCollaborators: generated from compose; renders and answers its checks.

use ely_travel::{TripCollaboratorsVariant, trip_collaborators};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_collaborators().variant(TripCollaboratorsVariant::Inline))))
}

#[test]
fn trip_collaborators_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INVITE TO TRIP").unwrap(), "missing {}; on screen: {:?}", "text:INVITE TO TRIP", app.screen().texts());
}
