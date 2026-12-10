//! 1352 CompressorPanel: generated from compose; renders and answers its checks.

use ely_audio::{compressor_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_panel().points(vec![0.0, 0.0, 0.6, 0.6, 1.0, 0.75]).threshold(-18.0).ratio(4.0).times(vec![0.2, 0.5]).reduction(0.25))))
}

#[test]
fn compressor_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Threshold").unwrap(), "missing {}; on screen: {:?}", "label:Threshold", app.screen().texts());
}
