//! 1936 NoiseSuppression: generated from compose; renders and answers its checks.

use ely_social::{noise_suppression};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_suppression().checked(false).on_change(move |v: &bool| said.set(format!("filter {v}").into())))))
}

#[test]
fn noise_suppression_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Suppress noise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter true").unwrap(), "missing {}; on screen: {:?}", "text:said:filter true", app.screen().texts());
}
