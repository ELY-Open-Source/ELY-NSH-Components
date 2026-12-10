//! 1411 WaveformScope: generated from compose; renders and answers its checks.

use ely_video::{waveform_scope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_scope().samples(vec![-0.4, 0.2, 0.7, 0.1]).peak(98.0).on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn waveform_scope_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/98/").unwrap(), "missing {}; on screen: {:?}", "label:/98/", app.screen().texts());
    app.press("text:RGB PARADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}
