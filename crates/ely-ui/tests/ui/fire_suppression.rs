//! 2353 FireSuppression: generated from compose; renders and answers its checks.

use ely_energy::{fire_suppression};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_suppression().detectors(vec!["Smoke A".into()]).tripped(vec![0]).checked(true).on_arm(move |b: &bool| said.set(format!("arm {b}").into())))))
}

#[test]
fn fire_suppression_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Smoke A Tripped/i").unwrap(), "missing {}; on screen: {:?}", "label:/Smoke A Tripped/i", app.screen().texts());
    app.press("label:Suppression arming").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm false").unwrap(), "missing {}; on screen: {:?}", "text:said:arm false", app.screen().texts());
}
