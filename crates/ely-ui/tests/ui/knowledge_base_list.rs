//! 2569 KnowledgeBaseList: generated from compose; renders and answers its checks.

use ely_ai::{knowledge_base_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(knowledge_base_list().names(vec!["Handbook".into(), "Contracts".into()]).notes(vec!["".into(), "".into()]).totals(vec!["2".into(), "140".into(), "9,812".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn knowledge_base_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Contracts$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
    assert!(app.screen().matches("text:9,812").unwrap(), "missing {}; on screen: {:?}", "text:9,812", app.screen().texts());
}
