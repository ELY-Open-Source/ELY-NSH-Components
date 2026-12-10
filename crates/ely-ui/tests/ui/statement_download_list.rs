//! 0462 StatementDownloadList: generated from compose; renders and answers its checks.

use ely_finance::{statement_download_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(statement_download_list().month("2026-04").files(vec!["STATEMENT 2026-04".into()]).sizes(vec![240000.0]).dates(vec!["2026-05-02".into()])))
}

#[test]
fn statement_download_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STATEMENT 2026-04").unwrap(), "missing {}; on screen: {:?}", "text:STATEMENT 2026-04", app.screen().texts());
}
