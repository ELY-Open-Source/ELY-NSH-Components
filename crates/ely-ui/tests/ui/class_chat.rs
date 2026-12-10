//! 0958 ClassChat: generated from compose; renders and answers its checks.

use ely_education::{class_chat};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_chat().authors(vec!["Ms Lund".into()]).messages(vec!["Open page 42.".into()]).times(vec!["09:02".into()]).me("Omar").on_channel(move |i: &u32| said.set(format!("channel {i}").into()))))
}

#[test]
fn class_chat_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Open page 42.").unwrap(), "missing {}; on screen: {:?}", "text:Open page 42.", app.screen().texts());
    app.press("text:TEACHER ONLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:channel 1").unwrap(), "missing {}; on screen: {:?}", "text:said:channel 1", app.screen().texts());
}
