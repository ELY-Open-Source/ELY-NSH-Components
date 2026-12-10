//! 0881 ImageSeriesStrip: generated from compose; renders and answers its checks.

use ely_medical::{image_series_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(image_series_strip().images(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).series(vec!["AXIAL".into(), "CORONAL".into()])))
}

#[test]
fn image_series_strip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AXIAL").unwrap(), "missing {}; on screen: {:?}", "text:AXIAL", app.screen().texts());
}
