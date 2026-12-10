//! 1095 AuditLogTable: generated from compose; renders and answers its checks.

use ely_saas::{audit_log_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(audit_log_table().actors(vec!["Ana".into()]).actions(vec!["changed role".into()]).targets(vec!["Ben".into()]).times(vec!["09:40".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn audit_log_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}
