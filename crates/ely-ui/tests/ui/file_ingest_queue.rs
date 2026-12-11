//! 2583 FileIngestQueue: generated from compose; renders and answers its checks.

use ely_ai::{file_ingest_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_ingest_queue().files(vec!["handbook.pdf".into()]).progress(vec![0.5]).states(vec![1]).rates(vec![2048.0]).etas(vec![12.0]))))
}

#[test]
fn file_ingest_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/handbook\\.pdf/i").unwrap(), "missing {}; on screen: {:?}", "text:/handbook\\.pdf/i", app.screen().texts());
}
