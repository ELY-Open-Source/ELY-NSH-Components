//! 1059 WelcomeModal: generated from compose; renders and answers its checks.

use ely_saas::{welcome_modal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(welcome_modal().open(true).name("Ana").on_pick(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn welcome_modal_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE TEAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
