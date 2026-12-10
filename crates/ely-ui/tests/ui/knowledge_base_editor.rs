//! 1149 KnowledgeBaseEditor: generated from compose; renders and answers its checks.

use ely_saas::{knowledge_base_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1400.0)).child(knowledge_base_editor().sections(vec!["Billing".into()]).title("Add a seat").text("Open billing").tags(vec!["seats".into()]).on_save(move |e: &ely_saas::KnowledgeBaseEditorEvent| { let ely_saas::KnowledgeBaseEditorEvent::Save(t, _, _, g, s) = e; said.set(format!("save {t} {} {s}", g.len()).into()) }))))
}

#[test]
fn knowledge_base_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISHED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ARTICLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Add a seat 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save Add a seat 1 1", app.screen().texts());
}
