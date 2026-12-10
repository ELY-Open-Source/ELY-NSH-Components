//! 2010 WaveformScrubber: generated from compose; renders and answers its checks.

use ely_media::{waveform_scrubber};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_scrubber().peaks(vec![0.2, 0.8, 0.5]).at(65.0).length(300.0))))
}

#[test]
fn waveform_scrubber_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1:05").unwrap(), "missing {}; on screen: {:?}", "text:1:05", app.screen().texts());
}
