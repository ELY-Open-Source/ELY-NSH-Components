//! 1586 NotifyAction: generated from compose; renders and answers its checks.

use ely_home::{notify_action};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(notify_action().message("Garage left open").on_channel(move |i: &u32| said.set(format!("ch {i}").into())))))
}

#[test]
fn notify_action_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EMAIL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ch 2").unwrap(), "missing {}; on screen: {:?}", "text:said:ch 2", app.screen().texts());
}
