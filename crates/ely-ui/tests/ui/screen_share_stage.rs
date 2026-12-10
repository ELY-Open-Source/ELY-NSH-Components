//! 0959 ScreenShareStage: generated from compose; renders and answers its checks.

use ely_education::{screen_share_stage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(screen_share_stage().title("Slides").presenter("Ms Lund").on_request(move || said.set("request".into()))))
}

#[test]
fn screen_share_stage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request").unwrap(), "missing {}; on screen: {:?}", "text:said:request", app.screen().texts());
}
