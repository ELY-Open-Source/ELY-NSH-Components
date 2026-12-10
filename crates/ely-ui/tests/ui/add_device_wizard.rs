//! 1596 AddDeviceWizard: generated from compose; renders and answers its checks.

use ely_home::{add_device_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(add_device_wizard().on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn add_device_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pick device type.").unwrap(), "missing {}; on screen: {:?}", "text:Pick device type.", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}
