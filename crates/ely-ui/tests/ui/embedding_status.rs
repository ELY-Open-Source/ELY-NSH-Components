//! 2571 EmbeddingStatus: generated from compose; renders and answers its checks.

use ely_ai::{embedding_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(embedding_status().done(50.0).total(200.0).figures(vec!["12".into(), "200".into(), "50".into(), "0".into()]).on_rebuild(move || said.set("rebuild".into())))))
}

#[test]
fn embedding_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Indexer Idle/i").unwrap(), "missing {}; on screen: {:?}", "label:/Indexer Idle/i", app.screen().texts());
    app.press("text:REBUILD INDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rebuild").unwrap(), "missing {}; on screen: {:?}", "text:said:rebuild", app.screen().texts());
}
