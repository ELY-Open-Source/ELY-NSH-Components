//! 1000 ResourceLibrary: generated from compose; renders and answers its checks.

use ely_education::{resource_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(resource_library().path(vec!["Science".into()]).folders(vec!["Year 7".into()]).rows(vec![vec!["cells.pdf".into(), "48000".into(), "2026-11-02".into(), "PDF".into()]]).on_upload(move || said.set("upload".into()))))
}

#[test]
fn resource_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CELLS.PDF").unwrap(), "missing {}; on screen: {:?}", "text:CELLS.PDF", app.screen().texts());
    app.press("text:UPLOAD FILE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}
