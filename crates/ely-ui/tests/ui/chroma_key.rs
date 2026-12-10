//! 1416 ChromaKey: generated from compose; renders and answers its checks.

use ely_video::{chroma_key};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chroma_key().color("#2bd14b").values(vec![0.4, 0.2, 0.6]))))
}

#[test]
fn chroma_key_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Key color/i").unwrap(), "missing {}; on screen: {:?}", "label:/Key color/i", app.screen().texts());
}
