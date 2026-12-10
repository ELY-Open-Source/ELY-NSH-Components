//! 1467 VersionStack: generated from compose; renders and answers its checks.

use ely_video::{version_stack};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_stack().versions(vec!["v1".into(), "v2".into()]).times(vec!["Nov 3".into(), "Nov 9".into()]).notes(vec!["First cut".into(), "Tighter".into()]).current(1).on_upload(move || said.set("upload".into())))))
}

#[test]
fn version_stack_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD CUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}
