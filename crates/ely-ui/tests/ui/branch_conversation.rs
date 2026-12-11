//! 2545 BranchConversation: generated from compose; renders and answers its checks.

use ely_ai::{branch_conversation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(branch_conversation().prompt("Shorter please").branches(vec!["Take the 9:10.".into(), "Fly at noon.".into()]).value(1).author("Agent").on_fork(move || said.set("fork".into())))))
}

#[test]
fn branch_conversation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Fly at noon.").unwrap(), "missing {}; on screen: {:?}", "text:Fly at noon.", app.screen().texts());
    app.press("text:FORK BRANCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fork").unwrap(), "missing {}; on screen: {:?}", "text:said:fork", app.screen().texts());
}
