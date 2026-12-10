//! 1527 SceneEditor: generated from compose; renders and answers its checks.

use ely_home::{scene_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scene_editor().name("Reading").on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn scene_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE SCENE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
    assert!(app.screen().matches("text:NO DEVICES ADDED YET.").unwrap(), "missing {}; on screen: {:?}", "text:NO DEVICES ADDED YET.", app.screen().texts());
}
