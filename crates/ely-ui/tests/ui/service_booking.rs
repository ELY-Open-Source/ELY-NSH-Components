//! 1716 ServiceBooking: generated from compose; renders and answers its checks.

use ely_car::{service_booking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_booking().date("2026-05-14").on_book(move |e: &ely_car::ServiceBookingEvent| { let ely_car::ServiceBookingEvent::Book(_, d, _) = e; said.set(format!("book {d}").into()) }))))
}

#[test]
fn service_booking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK SERVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 2026-05-14").unwrap(), "missing {}; on screen: {:?}", "text:said:book 2026-05-14", app.screen().texts());
}
