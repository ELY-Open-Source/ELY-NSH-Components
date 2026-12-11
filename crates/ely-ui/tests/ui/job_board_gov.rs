//! 2519 JobBoardGov: generated from compose; renders and answers its checks.

use ely_gov::{job_board_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(job_board_gov().sectors(vec!["Care".into(), "Transport".into()]).jobs(vec![vec!["Care aide".into()], vec!["Bus driver".into()]]).groups(vec![0, 1]).on_apply(move |i: &u32| said.set(format!("apply {i}").into())))))
}

#[test]
fn job_board_gov_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Bus driver$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPLY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 1").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 1", app.screen().texts());
}
