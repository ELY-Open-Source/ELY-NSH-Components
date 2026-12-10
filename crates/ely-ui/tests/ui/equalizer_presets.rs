//! 1377 EqualizerPresets: generated from compose; renders and answers its checks.

use ely_audio::{equalizer_presets};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(equalizer_presets().presets(vec!["Flat".into(), "Bass".into()]).curves(vec![vec![0.0, 0.0], vec![6.0, 0.0]]).on_choose(move |i: &u32| said.set(format!("preset {i}").into())))))
}

#[test]
fn equalizer_presets_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BASS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:preset 1").unwrap(), "missing {}; on screen: {:?}", "text:said:preset 1", app.screen().texts());
}
