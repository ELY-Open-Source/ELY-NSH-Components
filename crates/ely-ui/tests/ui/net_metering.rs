//! 2380 NetMetering: generated from compose; renders and answers its checks.

use ely_energy::{net_metering};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(net_metering().net(214.0).credits(vec!["$61.40".into()]))))
}

#[test]
fn net_metering_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$61.40").unwrap(), "missing {}; on screen: {:?}", "text:$61.40", app.screen().texts());
}
