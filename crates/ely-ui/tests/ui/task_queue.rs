//! 0733 TaskQueue: generated from compose; renders and answers its checks.

use ely_logistics::{task_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(task_queue().rows(vec![vec!["PICK 118".into(), "A".into(), "10:30".into()], vec!["COUNT 9".into(), "C".into(), "11:00".into()]]).kinds(vec![1, 3])))
}

#[test]
fn task_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PICK 118").unwrap(), "missing {}; on screen: {:?}", "text:PICK 118", app.screen().texts());
    app.press("text:COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:PICK 118").unwrap(), "still shows {}; on screen: {:?}", "text:PICK 118", app.screen().texts());
}
