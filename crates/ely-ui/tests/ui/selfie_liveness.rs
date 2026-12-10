//! 0572 SelfieLiveness: generated from compose; renders and answers its checks.

use ely_banking::{selfie_liveness};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(selfie_liveness().src("stream://camera"))))
}

#[test]
fn selfie_liveness_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0%").unwrap(), "missing {}; on screen: {:?}", "text:0%", app.screen().texts());
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:0%").unwrap(), "still shows {}; on screen: {:?}", "text:0%", app.screen().texts());
}
