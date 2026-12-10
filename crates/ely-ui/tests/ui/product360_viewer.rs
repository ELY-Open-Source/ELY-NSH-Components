//! 0605 Product360Viewer: generated from compose; renders and answers its checks.

use ely_commerce::{product360_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product360_viewer().title("LAMP").frames(vec!["a.png".into(), "b.png".into(), "c.png".into(), "d.png".into()]).on_turn(move |i: &u32| said.set(format!("turn {i}").into()))))
}

#[test]
fn product360_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Rotate product view").unwrap(), "missing {}; on screen: {:?}", "label:Rotate product view", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:turn 1").unwrap(), "missing {}; on screen: {:?}", "text:said:turn 1", app.screen().texts());
}
