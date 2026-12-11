//! 2613 NodeLogDrawer: generated from compose; renders and answers its checks.

use ely_ai::{node_log_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_log_drawer().open(true).node("Summarize").lines(vec!["INFO: 180 tokens".into()]))))
}

#[test]
fn node_log_drawer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/180 tokens/").unwrap(), "missing {}; on screen: {:?}", "text:/180 tokens/", app.screen().texts());
}
