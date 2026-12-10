//! 1669 AmbientLighting: generated from compose; renders and answers its checks.

use ely_car::{ambient_lighting};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ambient_lighting().level(60.0).on_music(move |v: &bool| said.set(format!("music {v}").into())))))
}

#[test]
fn ambient_lighting_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Sync to music/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:music true").unwrap(), "missing {}; on screen: {:?}", "text:said:music true", app.screen().texts());
}
