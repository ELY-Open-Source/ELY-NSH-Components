//! 0724 ReceivingDock: generated from compose; renders and answers its checks.

use ely_logistics::{receiving_dock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(receiving_dock().doors(vec!["D1".into(), "D2".into()]).busy(vec![0]).rows(vec![vec!["TRK-88".into(), "NORDPOST".into(), "10:30".into(), "ON SITE".into()]]).on_assign(move |i: &u32| said.set(format!("assign {i}").into()))))
}

#[test]
fn receiving_dock_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRK-88").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ASSIGN DOOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:assign 0").unwrap(), "missing {}; on screen: {:?}", "text:said:assign 0", app.screen().texts());
}
