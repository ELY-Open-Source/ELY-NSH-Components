//! 1083 MembersTable: generated from compose; renders and answers its checks.

use ely_saas::{members_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(members_table().names(vec!["Ana Berg".into(), "Ben Lund".into()]).emails(vec!["ana@nord.io".into(), "ben@nord.io".into()]).roles(vec![0, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn members_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:Ben Lund").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
