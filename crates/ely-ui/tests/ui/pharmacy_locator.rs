//! 0908 PharmacyLocator: generated from compose; renders and answers its checks.

use ely_medical::{pharmacy_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_locator().pharmacies(vec!["Apotek 1 Storo".into()]).lines(vec!["0.8 KM · 08-22".into()]).places(vec![vec![0.5, 0.6]]).services(vec![vec![0]])))
}

#[test]
fn pharmacy_locator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.8 KM · 08-22").unwrap(), "missing {}; on screen: {:?}", "text:0.8 KM · 08-22", app.screen().texts());
}
