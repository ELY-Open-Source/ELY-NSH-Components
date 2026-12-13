//! 1348 TunerDisplay: generated from compose; renders and answers its checks.

use ely_audio::{tuner_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tuner_display().note("F#").cents(1.0).tunings(vec!["Standard".into()]))))
}

#[test]
fn tuner_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/ F #$/").unwrap(), "missing {}; on screen: {:?}", "label:/ F #$/", app.screen().texts());
}
