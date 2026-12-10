//! 1280 TempoTrack: generated from compose; renders and answers its checks.

use ely_audio::{tempo_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(tempo_track().tempos(vec![120.0, 124.0, 128.0]).tempo(124.0))))
}

#[test]
fn tempo_track_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/124/").unwrap(), "missing {}; on screen: {:?}", "text:/124/", app.screen().texts());
}
