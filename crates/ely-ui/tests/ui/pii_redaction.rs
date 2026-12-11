//! 2627 PiiRedaction: generated from compose; renders and answers its checks.

use ely_ai::{pii_redaction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pii_redaction().text("Mail ada@example.com").found(vec!["ada@example.com".into()]).kinds(vec!["Email".into()]))))
}

#[test]
fn pii_redaction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Mail ada@example.com").unwrap(), "missing {}; on screen: {:?}", "text:Mail ada@example.com", app.screen().texts());
}
