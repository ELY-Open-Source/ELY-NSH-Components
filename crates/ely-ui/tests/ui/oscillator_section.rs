//! 1312 OscillatorSection: generated from compose; renders and answers its checks.

use ely_audio::{oscillator_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oscillator_section().waves(vec!["Sine".into(), "Saw".into()]).coarse(0.5).fine(0.5).level(0.7).on_wave(move |i: &u32| said.set(format!("wave {i}").into())))))
}

#[test]
fn oscillator_section_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/saw/i").unwrap(), "missing {}; on screen: {:?}", "text:/saw/i", app.screen().texts());
}
