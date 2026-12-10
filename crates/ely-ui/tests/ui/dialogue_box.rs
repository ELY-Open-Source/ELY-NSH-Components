//! 2089 DialogueBox: generated from compose; renders and answers its checks.

use ely_game::{dialogue_box};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dialogue_box().speaker("Mira").line("Hold the gate.").replies(vec!["Yes".into(), "No".into()]).on_reply(move |i: &u32| said.set(format!("reply {i}").into())))))
}

#[test]
fn dialogue_box_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reply 1").unwrap(), "missing {}; on screen: {:?}", "text:said:reply 1", app.screen().texts());
}
