//! 1647 RecentDestinations: generated from compose; renders and answers its checks.

use ely_car::{recent_destinations};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recent_destinations().places(vec!["Riverside Gym".into()]).addresses(vec!["4 Quay St".into()]))))
}

#[test]
fn recent_destinations_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/riverside gym/i").unwrap(), "missing {}; on screen: {:?}", "text:/riverside gym/i", app.screen().texts());
}
