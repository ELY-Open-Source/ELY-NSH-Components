//! 0545 PaymentLinkGenerator: generated from compose; renders and answers its checks.

use ely_banking::{payment_link_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(payment_link_generator().base("pay://ely").currency("USD").on_share(move |l: &String| said.set(format!("share {l}").into())))))
}

#[test]
fn payment_link_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share pay://ely?amount=0.00&currency=USD&for=&reuse=0").unwrap(), "missing {}; on screen: {:?}", "text:said:share pay://ely?amount=0.00&currency=USD&for=&reuse=0", app.screen().texts());
}
