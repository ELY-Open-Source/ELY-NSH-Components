//! 1897 FriendRequests: generated from compose; renders and answers its checks.

use ely_social::{friend_requests};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(friend_requests().names(vec!["Ola".into()]).mutual(vec![3]).on_decline(move |i: &u32| said.set(format!("decline {i}").into())))))
}

#[test]
fn friend_requests_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline 0").unwrap(), "missing {}; on screen: {:?}", "text:said:decline 0", app.screen().texts());
}
