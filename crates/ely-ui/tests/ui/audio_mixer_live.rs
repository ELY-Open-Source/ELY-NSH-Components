//! 1487 AudioMixerLive: generated from compose; renders and answers its checks.

use ely_video::{audio_mixer_live};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_mixer_live().inputs(vec!["Host".into(), "Guest".into()]).levels(vec![-12.0, -18.0]).gains(vec![0.0, -3.0, 0.0]))))
}

#[test]
fn audio_mixer_live_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/host/i").unwrap(), "missing {}; on screen: {:?}", "text:/host/i", app.screen().texts());
}
