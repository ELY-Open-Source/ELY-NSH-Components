//! 1359 FlangerPanel: generated from compose; renders and answers its checks.

use ely_audio::{flanger_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flanger_panel().samples(vec![0.0, 1.0, 0.0, -1.0]).rate(0.0).delay(0.3).feedback(0.6).on_negative(move |v: &bool| said.set(format!("neg {v}").into())))))
}

#[test]
fn flanger_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Invert feedback").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:neg true").unwrap(), "missing {}; on screen: {:?}", "text:said:neg true", app.screen().texts());
}
