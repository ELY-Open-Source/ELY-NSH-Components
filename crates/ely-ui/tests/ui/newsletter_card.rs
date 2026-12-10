//! 1975 NewsletterCard: generated from compose; renders and answers its checks.

use ely_media::{newsletter_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(newsletter_card().name("Morning").on_sign_up(move |e: &String| said.set(format!("up {e}").into())))))
}

#[test]
fn newsletter_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SIGN UP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter a valid email address.").unwrap(), "missing {}; on screen: {:?}", "text:Enter a valid email address.", app.screen().texts());
}
