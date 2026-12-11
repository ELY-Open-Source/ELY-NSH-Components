//! 2542 VoiceModeOrb: generated from compose; renders and answers its checks.

use ely_ai::{voice_mode_orb};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_mode_orb().samples(vec![0.0, 0.8, -0.6, 0.2]).level(0.6).phase(2).on_end(move || said.set("end".into())))))
}

#[test]
fn voice_mode_orb_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:END VOICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
