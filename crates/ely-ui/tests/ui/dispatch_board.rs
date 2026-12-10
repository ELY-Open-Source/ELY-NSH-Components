//! 0760 DispatchBoard: generated from compose; renders and answers its checks.

use ely_logistics::{dispatch_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispatch_board().loads(vec!["LD-104".into()]).lanes(vec![0])))
}

#[test]
fn dispatch_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LD-104").unwrap(), "missing {}; on screen: {:?}", "text:LD-104", app.screen().texts());
}
