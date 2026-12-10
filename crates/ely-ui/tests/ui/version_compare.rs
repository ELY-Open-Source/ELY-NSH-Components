//! 1468 VersionCompare: generated from compose; renders and answers its checks.

use ely_video::{version_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_compare().versions(vec!["v1".into(), "v2".into()]))))
}

#[test]
fn version_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VERSION A").unwrap(), "missing {}; on screen: {:?}", "text:VERSION A", app.screen().texts());
}
