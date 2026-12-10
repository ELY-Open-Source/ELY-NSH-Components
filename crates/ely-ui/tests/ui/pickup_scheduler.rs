//! 0717 PickupScheduler: generated from compose; renders and answers its checks.

use ely_logistics::{PickupSchedulerEvent, pickup_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pickup_scheduler().windows(vec!["09-12".into(), "13-17".into()]).on_book(move |e: &PickupSchedulerEvent| { let PickupSchedulerEvent::Book(_, w, _) = e; said.set(format!("book {w}").into()) })))
}

#[test]
fn pickup_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:13-17").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SCHEDULE PICKUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}
