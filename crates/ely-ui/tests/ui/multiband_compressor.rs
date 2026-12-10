//! 1363 MultibandCompressor: generated from compose; renders and answers its checks.

use ely_audio::{multiband_compressor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multiband_compressor().crossovers(vec![200.0, 3000.0]).thresholds(vec![0.6, 0.5, 0.7]).reductions(vec![0.2, 0.5, 0.1]))))
}

#[test]
fn multiband_compressor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CROSSOVER POINTS").unwrap(), "missing {}; on screen: {:?}", "text:CROSSOVER POINTS", app.screen().texts());
}
