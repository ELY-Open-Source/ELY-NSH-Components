//! 1202 SpanDetail: generated from compose; renders and answers its checks.

use ely_devtools::{span_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(span_detail().name("db.query").id("ab12").status(1).facts(vec!["pg".into(), "SELECT".into(), "5 ms".into(), "20 ms".into()]).attributes("{\"rows\": 3}"))))
}

#[test]
fn span_detail_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ERROR").unwrap(), "missing {}; on screen: {:?}", "text:ERROR", app.screen().texts());
    assert!(app.screen().matches("text:SELECT").unwrap(), "missing {}; on screen: {:?}", "text:SELECT", app.screen().texts());
}
