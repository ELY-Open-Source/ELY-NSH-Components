//! 1473 TaskFromComment: generated from compose; renders and answers its checks.

use ely_video::{task_from_comment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_from_comment().author("Ana").comment("Swap the music at 1:12.").people(vec!["Leo".into()]).due("2026-12-14").on_create(move || said.set("create".into())))))
}

#[test]
fn task_from_comment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/swap the music/i").unwrap(), "missing {}; on screen: {:?}", "text:/swap the music/i", app.screen().texts());
    app.press("text:CREATE TASK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create").unwrap(), "missing {}; on screen: {:?}", "text:said:create", app.screen().texts());
}
