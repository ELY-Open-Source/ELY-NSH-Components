//! 1431 FaceTagging: generated from compose; renders and answers its checks.

use ely_video::{face_tagging};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(face_tagging().people(vec!["Ines".into(), "Tomas".into()]).tagged(vec!["Ines".into()]).on_tag(move |v: &Vec<String>| said.set(format!("tag {}", v.len()).into())))))
}

#[test]
fn face_tagging_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TOMAS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tag 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tag 2", app.screen().texts());
}
