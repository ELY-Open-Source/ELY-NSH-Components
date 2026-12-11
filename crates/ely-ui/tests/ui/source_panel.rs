//! 2533 SourcePanel: generated from compose; renders and answers its checks.

use ely_ai::{source_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_panel().titles(vec!["Fare table".into(), "Notes.pdf".into()]).domains(vec!["rail.example".into(), "Files".into()]).kinds(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn source_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FILES").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^Notes.pdf$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
