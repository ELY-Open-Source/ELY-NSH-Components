//! 1422 NoiseReduction: generated from compose; renders and answers its checks.

use ely_video::{noise_reduction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_reduction().luma(0.4).chroma(0.6).on_frames(move |i: &u32| said.set(format!("frames {i}").into())))))
}

#[test]
fn noise_reduction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frames 2").unwrap(), "missing {}; on screen: {:?}", "text:said:frames 2", app.screen().texts());
}
