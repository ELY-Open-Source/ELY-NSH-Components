//! 1820 ElevationProfile: generated from compose; renders and answers its checks.

use ely_travel::{elevation_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(elevation_profile().figures(vec!["412 m".into()]))))
}

#[test]
fn elevation_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/412 m/").unwrap(), "missing {}; on screen: {:?}", "text:/412 m/", app.screen().texts());
}
