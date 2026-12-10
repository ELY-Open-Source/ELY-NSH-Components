//! 1318 PresetBrowser: generated from compose; renders and answers its checks.

use ely_audio::{preset_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preset_browser().presets(vec!["Warm Pad".into(), "Sub Bass".into()]).kinds(vec![0, 1]).categories(vec!["Pads".into(), "Bass".into()]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[test]
fn preset_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/sub bass/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOAD PATCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:load 1").unwrap(), "missing {}; on screen: {:?}", "text:said:load 1", app.screen().texts());
}
