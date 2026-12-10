//! 1401 SafeAreaOverlay: generated from compose; renders and answers its checks.

use ely_video::{safe_area_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safe_area_overlay().ratio(1.78).on_show(move |i: &u32| said.set(format!("show {i}").into())))))
}

#[test]
fn safe_area_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACTION SAFE").unwrap(), "missing {}; on screen: {:?}", "text:ACTION SAFE", app.screen().texts());
    app.press("text:NONE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show 3").unwrap(), "missing {}; on screen: {:?}", "text:said:show 3", app.screen().texts());
    assert!(!app.screen().matches("text:ACTION SAFE").unwrap(), "still shows {}; on screen: {:?}", "text:ACTION SAFE", app.screen().texts());
}
