//! 1345 ResampleButton: generated from compose; renders and answers its checks.

use ely_audio::{resample_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resample_button().sources(vec!["Synth".into()]).rates(vec!["44.1 kHz".into(), "48 kHz".into()]).on_resample(move |e: &ely_audio::ResampleButtonEvent| { let ely_audio::ResampleButtonEvent::Resample(s, r) = e; said.set(format!("resample {s} {r}").into()) }))))
}

#[test]
fn resample_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:48 KHZ").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resample 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:resample 0 1", app.screen().texts());
}
