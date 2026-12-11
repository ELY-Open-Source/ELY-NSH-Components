//! 2544 ContextWindowMeter: generated from compose; renders and answers its checks.

use ely_ai::{context_window_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(context_window_meter().used(170000.0).limit(200000.0).sizes(vec![4.0, 12.0, 140.0, 14.0]))))
}

#[test]
fn context_window_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Capacity Near limit/i").unwrap(), "missing {}; on screen: {:?}", "label:/Capacity Near limit/i", app.screen().texts());
}
