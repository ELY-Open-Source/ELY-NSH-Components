//! 1526 SceneButton: generated from compose; renders and answers its checks.

use ely_nsh_home::{scene_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scene_button().name("Movie night").detail("Dims lounge to 20%").on_run(move || said.set("run".into())))))
}

#[test]
fn scene_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/movie night/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}
