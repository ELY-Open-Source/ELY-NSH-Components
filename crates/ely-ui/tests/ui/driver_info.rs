//! 1736 DriverInfo: generated from compose; renders and answers its checks.

use ely_travel::{driver_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_info().name("Sam Okafor").bio("Five years on the road"))))
}

#[test]
fn driver_info_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/five years on the road/i").unwrap(), "missing {}; on screen: {:?}", "text:/five years on the road/i", app.screen().texts());
}
