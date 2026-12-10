//! 1935 Voicemail: generated from compose; renders and answers its checks.

use ely_social::{voicemail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voicemail().names(vec!["Theo".into()]).times(vec!["Mon".into()]).on_delete(move || said.set("delete".into())))))
}

#[test]
fn voicemail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DELETE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:delete").unwrap(), "missing {}; on screen: {:?}", "text:said:delete", app.screen().texts());
}
