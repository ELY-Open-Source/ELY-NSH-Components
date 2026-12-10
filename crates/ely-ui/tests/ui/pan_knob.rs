//! 1294 PanKnob: generated from compose; renders and answers its checks.

use ely_audio::{pan_knob};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pan_knob().name("Pan").value(-0.3).on_change(move |v: &f32| said.set(format!("pan {v}").into())))))
}

#[test]
fn pan_knob_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CENTER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pan 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pan 0", app.screen().texts());
}
