//! 1666 ContactsList: generated from compose; renders and answers its checks.

use ely_car::{contacts_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contacts_list().names(vec!["Ada".into(), "Ben".into()]).numbers(vec!["1".into(), "2".into()]))))
}

#[test]
fn contacts_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ben/i").unwrap(), "missing {}; on screen: {:?}", "text:/ben/i", app.screen().texts());
}
