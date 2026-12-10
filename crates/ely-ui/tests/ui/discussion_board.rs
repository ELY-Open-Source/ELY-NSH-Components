//! 0964 DiscussionBoard: generated from compose; renders and answers its checks.

use ely_education::{discussion_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discussion_board().topic("Is Pluto a planet?").authors(vec!["Lina".into()]).posts(vec!["No, a dwarf planet.".into()]).times(vec!["2 h".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn discussion_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No, a dwarf planet.").unwrap(), "missing {}; on screen: {:?}", "text:No, a dwarf planet.", app.screen().texts());
    app.press("text:MOST REPLIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}
