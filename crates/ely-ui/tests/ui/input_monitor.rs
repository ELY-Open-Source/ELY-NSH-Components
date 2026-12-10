//! 1332 InputMonitor: generated from compose; renders and answers its checks.

use ely_audio::{input_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(input_monitor().modes(vec!["Off".into(), "Auto".into(), "On".into()]).volume(0.5).level(-20.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn input_monitor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 1", app.screen().texts());
}
