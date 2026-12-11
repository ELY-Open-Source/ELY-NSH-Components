//! 2570 DocumentChunkView: generated from compose; renders and answers its checks.

use ely_ai::{document_chunk_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_chunk_view().document("Handbook.pdf").chunks(vec!["Leave starts".into(), "Refunds take 5 days".into()]).tokens(vec![120, 96]).query("refund").on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn document_chunk_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Leave starts").unwrap(), "missing {}; on screen: {:?}", "text:Leave starts", app.screen().texts());
    app.press("text:02").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}
