//! 0583 TrustedDevicesList: generated from compose; renders and answers its checks.

use ely_banking::{trusted_devices_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trusted_devices_list().devices(vec!["IPHONE".into(), "PIXEL".into()]).current(0)))
}

#[test]
fn trusted_devices_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PIXEL").unwrap(), "missing {}; on screen: {:?}", "text:PIXEL", app.screen().texts());
    assert!(app.screen().matches("text:REMOVE").unwrap(), "missing {}; on screen: {:?}", "text:REMOVE", app.screen().texts());
}
