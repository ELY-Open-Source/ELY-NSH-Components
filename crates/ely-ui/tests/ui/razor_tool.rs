//! 1394 RazorTool: generated from compose; renders and answers its checks.

use ely_video::{razor_tool};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(razor_tool().peaks(vec![0.3, 0.9, 0.5]).cuts(vec![0.25, 0.5]).duration(12.0).on_arm(move |v: &bool| said.set(format!("arm {v}").into())))))
}

#[test]
fn razor_tool_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RAZOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm true").unwrap(), "missing {}; on screen: {:?}", "text:said:arm true", app.screen().texts());
}
