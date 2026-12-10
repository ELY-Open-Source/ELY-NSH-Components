//! 1048 SignUpCard: generated from compose; renders and answers its checks.

use ely_saas::{sign_up_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sign_up_card().brand("ACME").perks(vec!["SSO included".into()]).on_sign_in(move || said.set("sign in".into()))))
}

#[test]
fn sign_up_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SSO INCLUDED").unwrap(), "missing {}; on screen: {:?}", "text:SSO INCLUDED", app.screen().texts());
    app.press("text:Already have an account? Sign in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sign in").unwrap(), "missing {}; on screen: {:?}", "text:said:sign in", app.screen().texts());
}
