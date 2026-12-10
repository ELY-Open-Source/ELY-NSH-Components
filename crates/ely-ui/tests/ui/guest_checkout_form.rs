//! 0640 GuestCheckoutForm: generated from compose; renders and answers its checks.

use ely_commerce::{GuestCheckoutFormEvent, guest_checkout_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(guest_checkout_form().email("ana@nord.example").on_submit(move |e: &GuestCheckoutFormEvent| if let GuestCheckoutFormEvent::Submit(e, a) = e { said.set(format!("guest {e} {a}").into()) })))
}

#[test]
fn guest_checkout_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:guest ana@nord.example false").unwrap(), "missing {}; on screen: {:?}", "text:said:guest ana@nord.example false", app.screen().texts());
}
