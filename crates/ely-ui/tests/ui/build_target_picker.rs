//! 2181 BuildTargetPicker: generated from compose; renders and answers its checks.

use ely_game::{BuildTargetPickerEvent, build_target_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(build_target_picker().on_build(move |e: &BuildTargetPickerEvent| if let BuildTargetPickerEvent::Build(p, c) = e { said.set(format!("build {} {c}", p.len()).into()) }))))
}

#[test]
fn build_target_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IOS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/1/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:build 1 0").unwrap(), "missing {}; on screen: {:?}", "text:said:build 1 0", app.screen().texts());
}
