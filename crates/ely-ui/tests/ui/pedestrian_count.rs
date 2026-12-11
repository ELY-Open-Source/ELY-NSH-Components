//! 2479 PedestrianCount: generated from compose; renders and answers its checks.

use ely_gov::{pedestrian_count};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pedestrian_count().place("Market Square").today(18240).counts(vec![300.0, 420.0]).facts(vec!["12:15".into(), "190".into()]))))
}

#[test]
fn pedestrian_count_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Market Square$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Market Square$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^12:15$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^12:15$/i", app.screen().texts());
}
