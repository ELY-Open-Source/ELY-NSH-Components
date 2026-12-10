//! 1242 ScaleControl: generated from compose; renders and answers its checks.

use ely_devtools::{scale_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scale_control().current(3).min(1).max(10).on_apply(move |n: &u32| said.set(format!("apply {n}").into())))))
}

#[test]
fn scale_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:+1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SCALE SERVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 4").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 4", app.screen().texts());
}
