//! 2574 MemoryViewer: generated from compose; renders and answers its checks.

use ely_ai::{memory_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(memory_viewer().memories(vec!["Prefers aisle seats".into(), "Repo uses pnpm".into()]).scopes(vec![0, 1]).dates(vec!["May 2".into(), "May 9".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn memory_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^Repo uses pnpm$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
