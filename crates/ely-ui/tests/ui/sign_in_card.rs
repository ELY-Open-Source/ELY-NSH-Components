//! 1045 SignInCard: generated from compose; renders and answers its checks.

use ely_saas::{sign_in_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sign_in_card().brand("ACME").on_join(move || said.set("join".into()))))
}

#[test]
fn sign_in_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Create an account").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join").unwrap(), "missing {}; on screen: {:?}", "text:said:join", app.screen().texts());
}
