//! 2629 AuditTrailAi: generated from compose; renders and answers its checks.

use ely_ai::{audit_trail_ai};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_trail_ai().events(vec!["Key created".into(), "Model changed".into()]).times(vec!["09:00".into(), "09:30".into()]).actors(vec!["".into(), "".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn audit_trail_ai_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Model changed/i").unwrap(), "missing {}; on screen: {:?}", "text:/Model changed/i", app.screen().texts());
    app.press("text:EXPORT CSV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}
