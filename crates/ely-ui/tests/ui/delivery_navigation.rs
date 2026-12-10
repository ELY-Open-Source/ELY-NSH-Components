//! 0781 DeliveryNavigation: generated from compose; renders and answers its checks.

use ely_logistics::{delivery_navigation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_navigation().turns(vec!["LEFT ON STORGATA".into()]).distance("240").stop("STORGATA 4").window("09-11").on_arrived(move || said.set("arrived".into()))))
}

#[test]
fn delivery_navigation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ARRIVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arrived").unwrap(), "missing {}; on screen: {:?}", "text:said:arrived", app.screen().texts());
}
