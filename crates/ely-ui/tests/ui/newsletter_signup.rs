//! 0677 NewsletterSignup: generated from compose; renders and answers its checks.

use ely_commerce::{newsletter_signup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(newsletter_signup().on_subscribe(move |e: &String| said.set(format!("sub {}", e.len()).into()))))
}

#[test]
fn newsletter_signup_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACCEPT STUDIO EMAILS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub 0").unwrap(), "missing {}; on screen: {:?}", "text:said:sub 0", app.screen().texts());
}
