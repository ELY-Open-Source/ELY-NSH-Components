//! 0791 RedirectDeliveryForm: generated from compose; renders and answers its checks.

use ely_logistics::{RedirectDeliveryFormEvent, redirect_delivery_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(redirect_delivery_form().on_redirect(move |e: &RedirectDeliveryFormEvent| { let RedirectDeliveryFormEvent::Redirect(c, _) = e; said.set(format!("redirect {c}").into()) })))
}

#[test]
fn redirect_delivery_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOLD AT DEPOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Parcel will be held at the local depot for 7 days.").unwrap(), "missing {}; on screen: {:?}", "text:Parcel will be held at the local depot for 7 days.", app.screen().texts());
    app.press("text:SAVE INSTRUCTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redirect 3").unwrap(), "missing {}; on screen: {:?}", "text:said:redirect 3", app.screen().texts());
}
