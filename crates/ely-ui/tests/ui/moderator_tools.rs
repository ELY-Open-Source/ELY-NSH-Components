//! 1907 ModeratorTools: generated from compose; renders and answers its checks.

use ely_social::{moderator_tools};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(moderator_tools().member("spammer42").on_timeout(move |i: &u32| said.set(format!("timeout {i}").into())))))
}

#[test]
fn moderator_tools_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TIMEOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:timeout 0").unwrap(), "missing {}; on screen: {:?}", "text:said:timeout 0", app.screen().texts());
}
