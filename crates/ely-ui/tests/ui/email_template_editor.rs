//! 1135 EmailTemplateEditor: generated from compose; renders and answers its checks.

use ely_saas::{email_template_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(email_template_editor().templates(vec!["Welcome".into()]).subjects(vec!["Hi there".into()]).bodies(vec!["Glad you joined".into()]).on_save(move |e: &ely_saas::EmailTemplateEditorEvent| { if let ely_saas::EmailTemplateEditorEvent::Save(_, s, _) = e { said.set(format!("save {s}").into()) } }))))
}

#[test]
fn email_template_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE TEMPLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Hi there").unwrap(), "missing {}; on screen: {:?}", "text:said:save Hi there", app.screen().texts());
}
