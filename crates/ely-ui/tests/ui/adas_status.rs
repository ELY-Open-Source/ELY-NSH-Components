//! 1622 AdasStatus: generated from compose; renders and answers its checks.

use ely_car::{adas_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(adas_status().states(vec![2, 1, 0]))))
}

#[test]
fn adas_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACTIVE").unwrap(), "missing {}; on screen: {:?}", "text:ACTIVE", app.screen().texts());
}
