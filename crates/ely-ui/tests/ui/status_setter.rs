//! 1892 StatusSetter: generated from compose; renders and answers its checks.

use ely_social::{status_setter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(status_setter().status("Heads down").on_clear(move || said.set("clear".into())))))
}

#[test]
fn status_setter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
