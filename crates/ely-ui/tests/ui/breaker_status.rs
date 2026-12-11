//! 2301 BreakerStatus: generated from compose; renders and answers its checks.

use ely_energy::{breaker_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(breaker_status().name("Q12").checked(true).ratings(vec!["2000 A".into()]))))
}

#[test]
fn breaker_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Q12 Closed/i").unwrap(), "missing {}; on screen: {:?}", "label:/Q12 Closed/i", app.screen().texts());
    assert!(app.screen().matches("text:2000 A").unwrap(), "missing {}; on screen: {:?}", "text:2000 A", app.screen().texts());
}
