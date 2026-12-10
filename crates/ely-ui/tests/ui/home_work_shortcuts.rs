//! 1648 HomeWorkShortcuts: generated from compose; renders and answers its checks.

use ely_car::{home_work_shortcuts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_work_shortcuts().times(vec!["18 min".into(), "32 min".into()]))))
}

#[test]
fn home_work_shortcuts_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/32 min/").unwrap(), "missing {}; on screen: {:?}", "text:/32 min/", app.screen().texts());
}
