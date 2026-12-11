//! 2591 GraderConfig: generated from compose; renders and answers its checks.

use ely_ai::{GraderConfigEvent, grader_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grader_config().pass(0.7).on_save(move |e: &GraderConfigEvent| { let GraderConfigEvent::Save(k, _, p) = e; said.set(format!("save {k} {p}").into()) }))))
}

#[test]
fn grader_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:JUDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE GRADER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 2 0.7").unwrap(), "missing {}; on screen: {:?}", "text:said:save 2 0.7", app.screen().texts());
}
