//! 0882 WindowLevelControl: generated from compose; renders and answers its checks.

use ely_medical::{WindowLevelControlEvent, window_level_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(window_level_control().on_change(move |e: &WindowLevelControlEvent| { let WindowLevelControlEvent::Change(w, l) = e; said.set(format!("wl {w:.0} {l:.0}").into()) })))
}

#[test]
fn window_level_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LUNG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wl 1500 -600").unwrap(), "missing {}; on screen: {:?}", "text:said:wl 1500 -600", app.screen().texts());
}
