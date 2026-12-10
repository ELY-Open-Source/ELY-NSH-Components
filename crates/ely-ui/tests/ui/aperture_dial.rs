//! 1449 ApertureDial: generated from compose; renders and answers its checks.

use ely_video::{aperture_dial};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(aperture_dial().stops(vec!["f/1.8".into(), "f/2.8".into(), "f/8".into()]).value(2))))
}

#[test]
fn aperture_dial_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Deep").unwrap(), "missing {}; on screen: {:?}", "text:Deep", app.screen().texts());
}
