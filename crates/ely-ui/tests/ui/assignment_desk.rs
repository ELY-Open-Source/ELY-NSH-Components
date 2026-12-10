//! 2055 AssignmentDesk: generated from compose; renders and answers its checks.

use ely_media::{assignment_desk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(assignment_desk().stories(vec!["Port".into()]).stages(vec![0]).on_pitch(move || said.set("pitch".into())))))
}

#[test]
fn assignment_desk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW PITCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pitch").unwrap(), "missing {}; on screen: {:?}", "text:said:pitch", app.screen().texts());
}
