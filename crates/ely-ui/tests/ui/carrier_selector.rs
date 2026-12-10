//! 0768 CarrierSelector: generated from compose; renders and answers its checks.

use ely_logistics::{carrier_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carrier_selector().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).scores(vec![4, 3]).on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn carrier_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FJORDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:AWARD LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}
