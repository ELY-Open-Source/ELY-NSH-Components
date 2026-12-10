//! 1770 RentalTimer: generated from compose; renders and answers its checks.

use ely_travel::{rental_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rental_timer().elapsed(754).running(true).on_pause(move |v: &bool| said.set(format!("pause {v}").into())))))
}

#[test]
fn rental_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAUSE RIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pause true").unwrap(), "missing {}; on screen: {:?}", "text:said:pause true", app.screen().texts());
}
