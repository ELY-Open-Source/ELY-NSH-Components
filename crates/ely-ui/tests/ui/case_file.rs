//! 2493 CaseFile: generated from compose; renders and answers its checks.

use ely_gov::{case_file};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_file().case("C-2026-1187 Burglary").counts(vec![1]).fields(vec!["Officer".into()]).values(vec!["Sgt Wu".into()]).files(vec!["statement.pdf".into()]).sizes(vec![240000.0]))))
}

#[test]
fn case_file_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^C-2026-1187 Burglary$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^C-2026-1187 Burglary$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^statement.pdf$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^statement.pdf$/i", app.screen().texts());
}
