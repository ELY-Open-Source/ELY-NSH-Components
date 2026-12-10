//! 1321 DrumKitPads: generated from compose; renders and answers its checks.

use ely_audio::{drum_kit_pads};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_kit_pads().kits(vec!["808".into()]).pads(vec!["Kick".into(), "Snare".into()]))))
}

#[test]
fn drum_kit_pads_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/snare/i").unwrap(), "missing {}; on screen: {:?}", "text:/snare/i", app.screen().texts());
}
