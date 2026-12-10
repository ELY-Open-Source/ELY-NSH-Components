//! 0735 DockScheduler: generated from compose; renders and answers its checks.

use ely_logistics::{dock_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dock_scheduler().start("2026-12-07").doors(vec!["D1".into()]).bookings(vec![vec!["0".into(), "09:00".into(), "10:00".into(), "NORDPOST".into(), "D1".into()]]).on_book(move || said.set("book".into()))))
}

#[test]
fn dock_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK DOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}
