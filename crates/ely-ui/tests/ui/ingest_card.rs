//! 1430 IngestCard: generated from compose; renders and answers its checks.

use ely_video::{ingest_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ingest_card().card("A CAM 004").used(72.0).facts(vec!["48".into(), "212 GB".into(), "Venice 2".into()]).on_offload(move || said.set("offload".into())))))
}

#[test]
fn ingest_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:212 GB").unwrap(), "missing {}; on screen: {:?}", "text:212 GB", app.screen().texts());
    app.press("text:OFFLOAD CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offload").unwrap(), "missing {}; on screen: {:?}", "text:said:offload", app.screen().texts());
}
