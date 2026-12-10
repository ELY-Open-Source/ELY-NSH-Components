//! 1396 SpeedRampEditor: generated from compose; renders and answers its checks.

use ely_video::{speed_ramp_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_ramp_editor().points(vec![0.0, 0.25, 1.0, 0.25]).seconds(10.0).on_blend(move |v: &bool| said.set(format!("blend {v}").into())))))
}

#[test]
fn speed_ramp_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/20.0/").unwrap(), "missing {}; on screen: {:?}", "label:/20.0/", app.screen().texts());
    app.press("text:OPTICAL FLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:blend true").unwrap(), "missing {}; on screen: {:?}", "text:said:blend true", app.screen().texts());
}
