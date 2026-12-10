//! 1303 StereoWidthControl: generated from compose; renders and answers its checks.

use ely_audio::{stereo_width_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(stereo_width_control().width(120.0).side(0.4).on_mono(move |v: &bool| said.set(format!("mono {v}").into())))))
}

#[test]
fn stereo_width_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MONO CHECK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mono true").unwrap(), "missing {}; on screen: {:?}", "text:said:mono true", app.screen().texts());
}
