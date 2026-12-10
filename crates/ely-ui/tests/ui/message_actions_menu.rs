//! 1856 MessageActionsMenu: generated from compose; renders and answers its checks.

use ely_social::{message_actions_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_actions_menu().open(true).preview("See you at ten").on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn message_actions_menu_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FORWARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
