//! 2062 RealtimeTraffic: generated from compose; renders and answers its checks.

use ely_media::{realtime_traffic};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(realtime_traffic().now("12,480").change("+6%"))))
}

#[test]
fn realtime_traffic_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12,480/").unwrap(), "missing {}; on screen: {:?}", "text:/12,480/", app.screen().texts());
}
