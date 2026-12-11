//! 2397 DrillingProgress: generated from compose; renders and answers its checks.

use ely_energy::{drilling_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drilling_progress().section(2).depth("3412"))))
}

#[test]
fn drilling_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3412").unwrap(), "missing {}; on screen: {:?}", "text:3412", app.screen().texts());
}
