//! 1718 RecallNotice: generated from compose; renders and answers its checks.

use ely_car::{recall_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recall_notice().title("Seat belt").body("Check the buckle").on_book(move || said.set("book".into())))))
}

#[test]
fn recall_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK REPAIR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}
