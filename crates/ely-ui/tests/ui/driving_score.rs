//! 1722 DrivingScore: generated from compose; renders and answers its checks.

use ely_car::{driving_score};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driving_score().score(86.0).parts(vec![4.0, 3.0, 5.0, 4.0]))))
}

#[test]
fn driving_score_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Driving habits/i").unwrap(), "missing {}; on screen: {:?}", "label:/Driving habits/i", app.screen().texts());
}
