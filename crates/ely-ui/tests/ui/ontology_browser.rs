//! 2579 OntologyBrowser: generated from compose; renders and answers its checks.

use ely_ai::{ontology_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ontology_browser().path(vec!["Thing".into(), "Place".into()]).classes(vec!["City".into(), "Station".into()]).depths(vec![0, 1]).instances(vec!["412".into(), "88".into()]).properties(vec!["6".into(), "4".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn ontology_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Station$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
