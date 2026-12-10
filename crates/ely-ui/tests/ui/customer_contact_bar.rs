//! 0789 CustomerContactBar: generated from compose; renders and answers its checks.

use ely_logistics::{customer_contact_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_contact_bar().name("ANA BERG").on_contact(move |i: &u32| said.set(format!("contact {i}").into()))))
}

#[test]
fn customer_contact_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No contact logged yet.").unwrap(), "missing {}; on screen: {:?}", "text:No contact logged yet.", app.screen().texts());
    app.press("text:TEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:contact 1").unwrap(), "missing {}; on screen: {:?}", "text:said:contact 1", app.screen().texts());
}
