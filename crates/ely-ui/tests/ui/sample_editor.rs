//! 1336 SampleEditor: generated from compose; renders and answers its checks.

use ely_audio::{sample_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_editor().name("Snare 04").peaks(vec![0.9, 0.4, 0.1]).duration(1.5))))
}

#[test]
fn sample_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.50 s").unwrap(), "missing {}; on screen: {:?}", "text:1.50 s", app.screen().texts());
}
