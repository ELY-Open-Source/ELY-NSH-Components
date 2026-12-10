//! 1414 MaskTool: generated from compose; renders and answers its checks.

use ely_video::{mask_tool};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mask_tool().feather(24.0).opacity(80.0).on_shape(move |i: &u32| said.set(format!("shape {i}").into())))))
}

#[test]
fn mask_tool_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shape 2").unwrap(), "missing {}; on screen: {:?}", "text:said:shape 2", app.screen().texts());
}
