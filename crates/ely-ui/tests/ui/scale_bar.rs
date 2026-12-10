//! 1809 ScaleBar: generated from compose; renders and answers its checks.

use ely_travel::{scale_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scale_bar().metres(2000.0))))
}

#[test]
fn scale_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^2 km$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^2 km$/i", app.screen().texts());
}
