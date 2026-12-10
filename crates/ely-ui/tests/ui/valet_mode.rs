//! 1687 ValetMode: generated from compose; renders and answers its checks.

use ely_car::{valet_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(valet_mode().checked(true))))
}

#[test]
fn valet_mode_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACTIVE").unwrap(), "missing {}; on screen: {:?}", "text:ACTIVE", app.screen().texts());
}
