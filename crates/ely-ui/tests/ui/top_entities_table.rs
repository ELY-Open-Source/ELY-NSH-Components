//! 1071 TopEntitiesTable: generated from compose; renders and answers its checks.

use ely_saas::{top_entities_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_entities_table().names(vec!["Acme".into(), "Nord".into()]).values(vec![10.0, 30.0]).unit("USD").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_entities_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75.0%").unwrap(), "missing {}; on screen: {:?}", "text:75.0%", app.screen().texts());
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
