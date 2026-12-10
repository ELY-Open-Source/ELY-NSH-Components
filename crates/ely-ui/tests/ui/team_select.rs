//! 2133 TeamSelect: generated from compose; renders and answers its checks.

use ely_game::{team_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(team_select().teams(vec!["Red".into(), "Blue".into()]).rosters(vec![vec!["Ana".into()], vec![]]).room(5).on_join(move |i: &u32| said.set(format!("join {i}").into())))))
}

#[test]
fn team_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:JOIN TEAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join 1").unwrap(), "missing {}; on screen: {:?}", "text:said:join 1", app.screen().texts());
}
