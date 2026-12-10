//! 2065 TaxonomyManager: generated from compose; renders and answers its checks.

use ely_media::{taxonomy_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(taxonomy_manager().terms(vec!["World".into(), "Asia".into()]).depths(vec![0, 1]).counts(vec![40, 12]).on_select(move |i: &u32| said.set(format!("term {i}").into())))))
}

#[test]
fn taxonomy_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:term 1").unwrap(), "missing {}; on screen: {:?}", "text:said:term 1", app.screen().texts());
}
