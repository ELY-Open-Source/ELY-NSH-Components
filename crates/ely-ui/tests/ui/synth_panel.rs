//! 1311 SynthPanel: generated from compose; renders and answers its checks.

use ely_audio::{synth_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(synth_panel().patch("Glass Pad").controls(vec!["Cutoff".into(), "Drive".into()]).values(vec![0.6, 0.2]).octave(3))))
}

#[test]
fn synth_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/glass pad/i").unwrap(), "missing {}; on screen: {:?}", "label:/glass pad/i", app.screen().texts());
}
