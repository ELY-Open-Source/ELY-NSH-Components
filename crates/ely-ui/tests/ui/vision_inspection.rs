//! 2251 VisionInspection: generated from compose; renders and answers its checks.

use ely_industry::{vision_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vision_inspection().score(97.2).threshold(95.0))))
}

#[test]
fn vision_inspection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Match score 97\\.2/").unwrap(), "missing {}; on screen: {:?}", "label:/Match score 97\\.2/", app.screen().texts());
    assert!(app.screen().matches("label:/Inspection Pass/").unwrap(), "missing {}; on screen: {:?}", "label:/Inspection Pass/", app.screen().texts());
}
