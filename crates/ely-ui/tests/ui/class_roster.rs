//! 0989 ClassRoster: generated from compose; renders and answers its checks.

use ely_education::{class_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_roster().class("7B").rows(vec![vec!["Omar Said".into(), "0712".into(), "R. Said".into(), "81".into()], vec!["Lina Haddad".into(), "0713".into(), "M. Haddad".into(), "88".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn class_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Lina Haddad").unwrap(), "missing {}; on screen: {:?}", "text:Lina Haddad", app.screen().texts());
    app.press("text:Lina Haddad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
