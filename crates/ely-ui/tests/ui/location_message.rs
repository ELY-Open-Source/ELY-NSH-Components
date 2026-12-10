//! 1851 LocationMessage: generated from compose; renders and answers its checks.

use ely_social::{location_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(location_message().place("Pier 4").address("4 Harbour Rd").on_directions(move || said.set("go".into())))))
}

#[test]
fn location_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}
