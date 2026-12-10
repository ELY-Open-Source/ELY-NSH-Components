//! 2103 ChapterSelect: generated from compose; renders and answers its checks.

use ely_game::{chapter_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chapter_select().names(vec!["Dawn".into(), "Dusk".into()]).unlocked(2).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn chapter_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DUSK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
