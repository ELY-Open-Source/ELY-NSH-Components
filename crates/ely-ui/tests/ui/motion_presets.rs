//! 1419 MotionPresets: generated from compose; renders and answers its checks.

use ely_video::{motion_presets};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(motion_presets().presets(vec!["Slow push".into(), "Drift left".into()]).hints(vec!["Scale in".into(), "Pan".into()]).seconds(2.0).on_preset(move |i: &u32| said.set(format!("preset {i}").into())))))
}

#[test]
fn motion_presets_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/drift left/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:preset 1").unwrap(), "missing {}; on screen: {:?}", "text:said:preset 1", app.screen().texts());
}
