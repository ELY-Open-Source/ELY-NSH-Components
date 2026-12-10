//! 1006 ContentImport: generated from compose; renders and answers its checks.

use ely_education::{content_import};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(content_import().files(vec!["unit3.imscc".into()]).progress(vec![1.0]).states(vec![1]).on_import(move || said.set("import".into()))))
}

#[test]
fn content_import_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START IMPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:import").unwrap(), "missing {}; on screen: {:?}", "text:said:import", app.screen().texts());
}
