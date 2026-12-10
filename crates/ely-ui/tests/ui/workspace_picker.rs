//! 1055 WorkspacePicker: generated from compose; renders and answers its checks.

use ely_saas::{workspace_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(workspace_picker().names(vec!["Nord".into(), "Fjord".into()]).details(vec!["Pro".into(), "Free".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn workspace_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FJORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
