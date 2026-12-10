//! 1292 MixerConsole: generated from compose; renders and answers its checks.

use ely_audio::{mixer_console};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mixer_console().channels(vec!["Kick".into(), "Bass".into()]).levels(vec![-6.0, -3.0, 0.0]).peaks(vec![-12.0, -8.0]))))
}

#[test]
fn mixer_console_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/kick/i").unwrap(), "missing {}; on screen: {:?}", "text:/kick/i", app.screen().texts());
}
