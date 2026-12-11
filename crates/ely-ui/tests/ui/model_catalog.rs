//! 2584 ModelCatalog: generated from compose; renders and answers its checks.

use ely_ai::{model_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_catalog().rows(vec![vec!["Atlas".into(), "Acme".into(), "200K".into(), "$3".into()], vec!["Lumen".into(), "Orbit".into(), "128K".into(), "$1".into()]]).kinds(vec!["Text".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn model_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lumen$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
