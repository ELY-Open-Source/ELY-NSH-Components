//! 1421 StabilizePanel: generated from compose; renders and answers its checks.

use ely_video::{stabilize_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stabilize_panel().smoothing(50.0).progress(30.0).on_analyze(move || said.set("analyze".into())))))
}

#[test]
fn stabilize_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ANALYZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:analyze").unwrap(), "missing {}; on screen: {:?}", "text:said:analyze", app.screen().texts());
}
