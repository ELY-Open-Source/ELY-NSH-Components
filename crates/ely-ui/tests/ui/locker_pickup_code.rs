//! 0787 LockerPickupCode: generated from compose; renders and answers its checks.

use ely_logistics::{locker_pickup_code};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_pickup_code().code("482913").locker("STORGATA · 14")))
}

#[test]
fn locker_pickup_code_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STORGATA · 14").unwrap(), "missing {}; on screen: {:?}", "text:STORGATA · 14", app.screen().texts());
}
