//! 1347 FieldRecorderScreen: generated from compose; renders and answers its checks.

use ely_audio::{field_recorder_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(field_recorder_screen().lines(vec!["ZOOM0042.WAV".into(), "48K 24BIT".into()]).levels(vec![-12.0, -14.0]).battery(0.6))))
}

#[test]
fn field_recorder_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/ZOOM0042/").unwrap(), "missing {}; on screen: {:?}", "label:/ZOOM0042/", app.screen().texts());
}
