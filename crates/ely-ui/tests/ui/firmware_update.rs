//! 1601 FirmwareUpdate: generated from compose; renders and answers its checks.

use ely_home::{firmware_update};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(firmware_update().versions("1.4.2 → 1.5.0").on_install(move || said.set("install".into())))))
}

#[test]
fn firmware_update_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INSTALL UPDATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:install").unwrap(), "missing {}; on screen: {:?}", "text:said:install", app.screen().texts());
}
