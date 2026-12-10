//! 0647 OrderCard: generated from compose; renders and answers its checks.

use ely_commerce::{order_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_card().order("NS-20418").date("APR 2").total("$49").status("SHIPPED").on_action(move |i: &u32| said.set(format!("act {i}").into()))))
}

#[test]
fn order_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHIPPED").unwrap(), "missing {}; on screen: {:?}", "text:SHIPPED", app.screen().texts());
    app.press("text:TRACK PARCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}
