//! 1333 LatencyIndicator: generated from compose; renders and answers its checks.

use ely_audio::{latency_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(latency_indicator().input(5.8).output(7.1).buffers(vec!["128".into(), "256".into()]).on_buffer(move |i: &u32| said.set(format!("buffer {i}").into())))))
}

#[test]
fn latency_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.9").unwrap(), "missing {}; on screen: {:?}", "text:12.9", app.screen().texts());
    assert!(app.screen().matches("text:HIGH MONITORING LATENCY").unwrap(), "missing {}; on screen: {:?}", "text:HIGH MONITORING LATENCY", app.screen().texts());
    app.press("text:256").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buffer 1").unwrap(), "missing {}; on screen: {:?}", "text:said:buffer 1", app.screen().texts());
}
