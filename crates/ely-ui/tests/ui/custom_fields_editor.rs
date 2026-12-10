//! 1133 CustomFieldsEditor: generated from compose; renders and answers its checks.

use ely_saas::{custom_fields_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(custom_fields_editor().names(vec!["Region".into()]).kinds(vec![1]).helps(vec!["Sales area".into()]).types(vec!["Text".into(), "Choice".into()]))))
}

#[test]
fn custom_fields_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:REGION").unwrap(), "missing {}; on screen: {:?}", "text:REGION", app.screen().texts());
    assert!(app.screen().matches("text:Choice").unwrap(), "missing {}; on screen: {:?}", "text:Choice", app.screen().texts());
}
