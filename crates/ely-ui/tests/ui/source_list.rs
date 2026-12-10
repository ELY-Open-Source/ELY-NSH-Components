//! 1486 SourceList: generated from compose; renders and answers its checks.

use ely_video::{source_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_list().sources(vec!["Camera 1".into(), "Slides".into()]).kinds(vec!["Video".into(), "Window".into()]).on_edit(move |k: &u32| said.set(format!("edit {k}").into())))))
}

#[test]
fn source_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit 0").unwrap(), "missing {}; on screen: {:?}", "text:said:edit 0", app.screen().texts());
}
