//! 1108 PaymentMethodCard: generated from compose; renders and answers its checks.

use ely_saas::{payment_method_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(payment_method_card().brand("VISA").last4("4242").expiry("08/28").on_remove(move || said.set("remove".into())))))
}

#[test]
fn payment_method_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4242/").unwrap(), "missing {}; on screen: {:?}", "text:/4242/", app.screen().texts());
    app.press("text:REPLACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:UPDATE CARD").unwrap(), "missing {}; on screen: {:?}", "text:UPDATE CARD", app.screen().texts());
    app.press("text:REMOVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}
