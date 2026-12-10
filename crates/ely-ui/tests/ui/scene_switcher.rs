//! 1485 SceneSwitcher: generated from compose; renders and answers its checks.

use ely_video::{SceneSwitcherEvent, scene_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scene_switcher().scenes(vec!["Intro".into(), "Talk".into()]).live(1).on_take(move |e: &SceneSwitcherEvent| if let SceneSwitcherEvent::Take(s, t) = e { said.set(format!("take {s} {t}").into()) }))))
}

#[test]
fn scene_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:take 1 1", app.screen().texts());
}
