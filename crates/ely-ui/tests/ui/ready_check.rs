//! 2132 ReadyCheck: generated from compose; renders and answers its checks.

use ely_game::{ready_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ready_check().left(8.0).total(10.0).accepted(3).players(10).on_accept(move || said.set("accept".into())))))
}

#[test]
fn ready_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACCEPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept").unwrap(), "missing {}; on screen: {:?}", "text:said:accept", app.screen().texts());
}
