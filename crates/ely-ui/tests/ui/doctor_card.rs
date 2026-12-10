//! 0836 DoctorCard: generated from compose; renders and answers its checks.

use ely_medical::{doctor_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_card().name("Dr. Eva Lund").specialty("Cardiology").values(vec!["4.8".into()]).score(5).on_book(move || said.set("book".into()))))
}

#[test]
fn doctor_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Cardiology").unwrap(), "missing {}; on screen: {:?}", "text:Cardiology", app.screen().texts());
    app.press("text:BOOK VISIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}
