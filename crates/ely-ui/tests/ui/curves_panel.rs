//! 1407 CurvesPanel: generated from compose; renders and answers its checks.

use ely_video::{curves_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curves_panel().points(vec![0.0, 0.1, 1.0, 0.9]).on_channel(move |i: &u32| said.set(format!("channel {i}").into())))))
}

#[test]
fn curves_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GREEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:channel 2").unwrap(), "missing {}; on screen: {:?}", "text:said:channel 2", app.screen().texts());
}
