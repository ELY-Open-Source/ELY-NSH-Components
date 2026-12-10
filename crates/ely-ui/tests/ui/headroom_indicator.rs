//! 1309 HeadroomIndicator: generated from compose; renders and answers its checks.

use ely_audio::{headroom_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(headroom_indicator().peak(-4.0).ceiling(-1.0))))
}

#[test]
fn headroom_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/3.0/").unwrap(), "missing {}; on screen: {:?}", "label:/3.0/", app.screen().texts());
}
