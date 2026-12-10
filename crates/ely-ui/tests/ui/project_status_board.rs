//! 1480 ProjectStatusBoard: generated from compose; renders and answers its checks.

use ely_video::{project_status_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(project_status_board().projects(vec!["Harbour doc".into()]).stages(vec![1]))))
}

#[test]
fn project_status_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/harbour doc/i").unwrap(), "missing {}; on screen: {:?}", "text:/harbour doc/i", app.screen().texts());
}
