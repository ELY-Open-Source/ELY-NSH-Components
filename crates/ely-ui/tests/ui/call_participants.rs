//! 1930 CallParticipants: generated from compose; renders and answers its checks.

use ely_social::{call_participants};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_participants().names(vec!["Theo".into()]).on_mute_all(move || said.set("all".into())))))
}

#[test]
fn call_participants_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MUTE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
