//! 1890 AvatarEditor: generated from compose; renders and answers its checks.

use ely_social::{avatar_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(avatar_editor().name("Mara").on_choose(move || said.set("choose".into())))))
}

#[test]
fn avatar_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHOOSE PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}
