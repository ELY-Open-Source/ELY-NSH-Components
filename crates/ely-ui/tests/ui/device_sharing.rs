//! 1610 DeviceSharing: generated from compose; renders and answers its checks.

use ely_home::{DeviceSharingVariant, device_sharing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_sharing().names(vec!["Ana Ruiz".into()]).link("https://home.example/s/42").variant(DeviceSharingVariant::Inline))))
}

#[test]
fn device_sharing_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHARE ACCESS").unwrap(), "missing {}; on screen: {:?}", "text:SHARE ACCESS", app.screen().texts());
}
