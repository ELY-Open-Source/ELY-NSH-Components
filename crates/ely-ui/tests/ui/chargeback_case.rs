//! 0543 ChargebackCase: generated from compose; renders and answers its checks.

use ely_banking::{chargeback_case};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(chargeback_case().status("OPEN").events(vec!["FILED".into()]).times(vec!["APR 2".into()]).on_respond(move || said.set("respond".into())))))
}

#[test]
fn chargeback_case_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OPEN").unwrap(), "missing {}; on screen: {:?}", "text:OPEN", app.screen().texts());
    app.press("text:SUBMIT RESPONSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:respond").unwrap(), "missing {}; on screen: {:?}", "text:said:respond", app.screen().texts());
}
