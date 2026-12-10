//! 1555 SirenButton: generated from compose; renders and answers its checks.

use ely_home::{siren_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(siren_button().running(true))))
}

#[test]
fn siren_button_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO SILENCE").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO SILENCE", app.screen().texts());
}
