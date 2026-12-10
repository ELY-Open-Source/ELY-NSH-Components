//! 0613 SortDropdown: generated from compose; renders and answers its checks.

use ely_commerce::{SortDropdownEvent, sort_dropdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sort_dropdown().orders(vec!["PRICE".into(), "NEWEST".into()]).on_change(move |e: &SortDropdownEvent| { let SortDropdownEvent::Change(i, u) = e; said.set(format!("sort {i} {u}").into()) })))
}

#[test]
fn sort_dropdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Sort descending").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 0 true", app.screen().texts());
}
