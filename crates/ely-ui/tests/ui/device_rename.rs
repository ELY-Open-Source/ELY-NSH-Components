//! 1607 DeviceRename: generated from compose; renders and answers its checks.

use ely_home::{device_rename};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_rename().value("Lamp 2"))))
}

#[test]
fn device_rename_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Press Enter to save the new name.").unwrap(), "missing {}; on screen: {:?}", "text:Press Enter to save the new name.", app.screen().texts());
}
