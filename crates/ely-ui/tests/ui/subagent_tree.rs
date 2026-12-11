//! 2551 SubagentTree: generated from compose; renders and answers its checks.

use ely_ai::{subagent_tree};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subagent_tree().agents(vec!["Lead".into(), "Researcher".into()]).depths(vec![0, 1]).tasks(vec!["Plan".into(), "Find fares".into()]).states(vec!["Running".into(), "Done".into()]).tokens(vec!["12K".into(), "4K".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn subagent_tree_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Researcher$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
