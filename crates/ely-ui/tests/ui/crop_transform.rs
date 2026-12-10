//! 1424 CropTransform: generated from compose; renders and answers its checks.

use ely_video::{crop_transform};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crop_transform().crop(vec![0.1, 0.1, 0.8, 0.8]).scale(100.0))))
}

#[test]
fn crop_transform_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/100/").unwrap(), "missing {}; on screen: {:?}", "text:/100/", app.screen().texts());
}
