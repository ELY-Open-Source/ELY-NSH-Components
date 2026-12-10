//! 2166 LevelEditorCanvas: generated from compose; renders and answers its checks.

use ely_game::{level_editor_canvas};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(level_editor_canvas().layers(vec!["Ground".into(), "Props".into()]).on_snap(move |i: &u32| said.set(format!("snap {i}").into())))))
}

#[test]
fn level_editor_canvas_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:16 PX").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap 2").unwrap(), "missing {}; on screen: {:?}", "text:said:snap 2", app.screen().texts());
}
