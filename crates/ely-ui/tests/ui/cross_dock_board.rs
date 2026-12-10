//! 0736 CrossDockBoard: generated from compose; renders and answers its checks.

use ely_logistics::{cross_dock_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cross_dock_board().nodes(vec!["IN 1".into(), "OUT 4".into()]).links(vec![vec![0.0, 1.0, 6.0]]).rows(vec![vec!["PAL-12".into(), "IN 1".into(), "OUT 4".into(), "11:40".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn cross_dock_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAL-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
