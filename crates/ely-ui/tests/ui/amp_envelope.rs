//! 1314 AmpEnvelope: generated from compose; renders and answers its checks.

use ely_audio::{amp_envelope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(amp_envelope().values(vec![0.01, 0.3, 0.7, 0.5]).velocity(0.5))))
}

#[test]
fn amp_envelope_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/10 ms/i").unwrap(), "missing {}; on screen: {:?}", "text:/10 ms/i", app.screen().texts());
    assert!(app.screen().matches("text:70%").unwrap(), "missing {}; on screen: {:?}", "text:70%", app.screen().texts());
}
