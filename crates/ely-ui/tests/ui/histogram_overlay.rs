//! 1460 HistogramOverlay: generated from compose; renders and answers its checks.

use ely_video::{histogram_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(histogram_overlay().values(vec![2.0, 8.0, 5.0]).clipping(2))))
}

#[test]
fn histogram_overlay_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Highlights Clipping/i").unwrap(), "missing {}; on screen: {:?}", "label:/Highlights Clipping/i", app.screen().texts());
}
