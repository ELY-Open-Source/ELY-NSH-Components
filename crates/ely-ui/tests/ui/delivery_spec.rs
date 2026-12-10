//! 1474 DeliverySpec: generated from compose; renders and answers its checks.

use ely_video::{delivery_spec};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delivery_spec().outlet("Northline TV").specs(vec!["MXF".into(), "XDCAM HD".into()]).note("Loudness over -23 LUFS is rejected."))))
}

#[test]
fn delivery_spec_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/-23 LUFS/").unwrap(), "missing {}; on screen: {:?}", "text:/-23 LUFS/", app.screen().texts());
}
