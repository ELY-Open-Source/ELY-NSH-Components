//! 1954 OnlineStatusToggle: generated from compose; renders and answers its checks.

use ely_social::{online_status_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(online_status_toggle().checked(true).on_audience(move |i: &u32| said.set(format!("who {i}").into())))))
}

#[test]
fn online_status_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOBODY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:who 2").unwrap(), "missing {}; on screen: {:?}", "text:said:who 2", app.screen().texts());
}
