//! 2020 DraftList: generated from compose; renders and answers its checks.

use ely_media::{draft_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(draft_list().titles(vec!["Kites".into()]).on_new(move || said.set("new".into())))))
}

#[test]
fn draft_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW DRAFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new").unwrap(), "missing {}; on screen: {:?}", "text:said:new", app.screen().texts());
}
