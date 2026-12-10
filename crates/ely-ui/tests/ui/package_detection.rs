//! 1551 PackageDetection: generated from compose; renders and answers its checks.

use ely_home::{package_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(package_detection().spot("Front porch").time("11:20").on_action(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn package_detection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}
