//! 1899 BlockedUsers: generated from compose; renders and answers its checks.

use ely_social::{blocked_users};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blocked_users().names(vec!["Spam Bot".into()]).dates(vec!["1 May".into()]).on_unblock(move |i: &u32| said.set(format!("unblock {i}").into())))))
}

#[test]
fn blocked_users_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNBLOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:UNBLOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unblock 0").unwrap(), "missing {}; on screen: {:?}", "text:said:unblock 0", app.screen().texts());
}
