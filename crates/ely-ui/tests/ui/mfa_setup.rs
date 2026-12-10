//! 1051 MfaSetup: generated from compose; renders and answers its checks.

use ely_saas::{mfa_setup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_setup().account("ana@nord.io").secret("JBSWY3DP").codes(vec!["a1b2-c3d4".into()]))))
}

#[test]
fn mfa_setup_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:JBSWY3DP").unwrap(), "missing {}; on screen: {:?}", "text:JBSWY3DP", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:6-DIGIT CODE").unwrap(), "missing {}; on screen: {:?}", "text:6-DIGIT CODE", app.screen().texts());
}
