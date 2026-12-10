//! 1365 DryWetKnob: generated from compose; renders and answers its checks.

use ely_audio::{dry_wet_knob};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dry_wet_knob().mix(0.25))))
}

#[test]
fn dry_wet_knob_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75").unwrap(), "missing {}; on screen: {:?}", "text:75", app.screen().texts());
    assert!(app.screen().matches("text:25").unwrap(), "missing {}; on screen: {:?}", "text:25", app.screen().texts());
}
