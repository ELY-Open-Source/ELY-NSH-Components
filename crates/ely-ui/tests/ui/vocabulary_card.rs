//! 0943 VocabularyCard: generated from compose; renders and answers its checks.

use ely_education::{vocabulary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vocabulary_card().word("ephemeral").sound("/ɪˈfem(ə)rəl/").facts(vec!["adjective".into(), "lasting a short time".into()]).on_listen(move || said.set("listen".into()))))
}

#[test]
fn vocabulary_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EPHEMERAL").unwrap(), "missing {}; on screen: {:?}", "text:EPHEMERAL", app.screen().texts());
    app.press("label:Play pronunciation").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen").unwrap(), "missing {}; on screen: {:?}", "text:said:listen", app.screen().texts());
}
