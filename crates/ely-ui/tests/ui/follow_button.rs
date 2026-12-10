//! 1883 FollowButton: generated from compose; renders and answers its checks.

use ely_social::{follow_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(follow_button().private(true).on_change(move |s: &u32| said.set(format!("state {s}").into())))))
}

#[test]
fn follow_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:state 2").unwrap(), "missing {}; on screen: {:?}", "text:said:state 2", app.screen().texts());
}
