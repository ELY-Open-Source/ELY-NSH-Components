//! 0635 AddressBookPicker: generated from compose; renders and answers its checks.

use ely_commerce::{address_book_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(address_book_picker().names(vec!["HOME".into(), "WORK".into()]).addresses(vec!["1 PIER".into(), "9 DOCK".into()]).on_change(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn address_book_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
