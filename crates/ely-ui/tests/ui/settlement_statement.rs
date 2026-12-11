//! 2361 SettlementStatement: generated from compose; renders and answers its checks.

use ely_energy::{settlement_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(settlement_statement().header(vec!["Nov 2026".into()]).on_download(move || said.set("download".into())))))
}

#[test]
fn settlement_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Nov 2026").unwrap(), "missing {}; on screen: {:?}", "text:Nov 2026", app.screen().texts());
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
