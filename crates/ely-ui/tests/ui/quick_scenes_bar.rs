//! 1528 QuickScenesBar: generated from compose; renders and answers its checks.

use ely_home::{quick_scenes_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quick_scenes_bar().scenes(vec!["Relax".into(), "Away".into()]).on_run(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn quick_scenes_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AWAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 1").unwrap(), "missing {}; on screen: {:?}", "text:said:run 1", app.screen().texts());
}
