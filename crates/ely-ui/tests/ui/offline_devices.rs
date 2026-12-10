//! 1609 OfflineDevices: generated from compose; renders and answers its checks.

use ely_home::{offline_devices};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(offline_devices().on_retry(move || said.set("retry".into())))))
}

#[test]
fn offline_devices_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ALL DEVICES ARE ONLINE.").unwrap(), "missing {}; on screen: {:?}", "text:ALL DEVICES ARE ONLINE.", app.screen().texts());
    app.press("text:RETRY ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retry").unwrap(), "missing {}; on screen: {:?}", "text:said:retry", app.screen().texts());
}
