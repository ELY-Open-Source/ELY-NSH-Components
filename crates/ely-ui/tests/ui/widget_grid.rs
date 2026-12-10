//! 1074 WidgetGrid: generated from compose; renders and answers its checks.

use ely_saas::{widget_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(widget_grid().titles(vec!["MRR".into(), "Churn".into()]).readings(vec!["48k".into(), "2%".into()]).values(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).on_edit(move |v: &bool| said.set(format!("edit {v}").into()))))
}

#[test]
fn widget_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT LAYOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit true").unwrap(), "missing {}; on screen: {:?}", "text:said:edit true", app.screen().texts());
}
