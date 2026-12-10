//! 1489 ViewerCount: generated from compose; renders and answers its checks.

use ely_video::{viewer_count};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(viewer_count().count("1,284").change("+12%").joined(vec!["Ana".into()]))))
}

#[test]
fn viewer_count_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1,284").unwrap(), "missing {}; on screen: {:?}", "text:1,284", app.screen().texts());
}
