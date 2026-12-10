//! 1287 SceneLauncher: generated from compose; renders and answers its checks.

use ely_audio::{scene_launcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scene_launcher().scenes(vec!["Intro".into(), "Chorus".into()]).tempos(vec![120.0, 128.0]).meters(vec!["4/4".into(), "4/4".into()]).on_launch(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn scene_launcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHORUS >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scene 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scene 1", app.screen().texts());
}
