//! 1060 SetupWizard: generated from compose; renders and answers its checks.

use ely_saas::{setup_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(setup_wizard().roles(vec!["Engineer".into()]).integrations(vec!["Slack".into()]))))
}

#[test]
fn setup_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WORKSPACE NAME").unwrap(), "missing {}; on screen: {:?}", "text:WORKSPACE NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:INVITE TEAMMATES").unwrap(), "missing {}; on screen: {:?}", "text:INVITE TEAMMATES", app.screen().texts());
}
