//! 1341 PitchShift: generated from compose; renders and answers its checks.

use ely_audio::{pitch_shift};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pitch_shift().semitones(-3.0).cents(25.0).on_formant(move |v: &bool| said.set(format!("formant {v}").into())))))
}

#[test]
fn pitch_shift_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Preserve formants").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:formant true").unwrap(), "missing {}; on screen: {:?}", "text:said:formant true", app.screen().texts());
}
