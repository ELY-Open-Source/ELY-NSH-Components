//! 2441 CctvWall: generated from compose; renders and answers its checks.

use ely_gov::{cctv_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cctv_wall().cameras(vec!["Gate 1".into(), "Square".into()]).sources(vec!["".into(), "".into()]))))
}

#[test]
fn cctv_wall_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate 1$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate 1$/i", app.screen().texts());
    app.press("text:3X3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Square$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Square$/i", app.screen().texts());
}
