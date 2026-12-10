//! 1483 StreamHealth: generated from compose; renders and answers its checks.

use ely_video::{stream_health};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stream_health().bars(4).figures(vec!["6000 kbps".into(), "60".into(), "0.1%".into(), "38 ms".into()]))))
}

#[test]
fn stream_health_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/6000 kbps/i").unwrap(), "missing {}; on screen: {:?}", "text:/6000 kbps/i", app.screen().texts());
}
