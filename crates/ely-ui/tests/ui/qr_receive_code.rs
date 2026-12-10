//! 0505 QrReceiveCode: generated from compose; renders and answers its checks.

use ely_banking::{qr_receive_code};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qr_receive_code().account("pay://acct/42").name("ANA").on_share(move |l: &String| said.set(format!("share {l}").into()))))
}

#[test]
fn qr_receive_code_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share pay://acct/42").unwrap(), "missing {}; on screen: {:?}", "text:said:share pay://acct/42", app.screen().texts());
}
