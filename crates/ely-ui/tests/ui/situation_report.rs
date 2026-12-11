//! 2464 SituationReport: generated from compose; renders and answers its checks.

use ely_gov::{situation_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(situation_report().title("Flood report 6").issued("Dec 9 18:00").sections(vec!["Summary".into(), "Needs".into()]).texts(vec!["Water falling.".into(), "More pumps.".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn situation_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Water falling.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Water falling.$/i", app.screen().texts());
    app.press("text:/^Needs$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^More pumps.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^More pumps.$/i", app.screen().texts());
    app.press("text:EXPORT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}
