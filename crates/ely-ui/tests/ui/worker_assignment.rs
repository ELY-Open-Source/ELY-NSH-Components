//! 0734 WorkerAssignment: generated from compose; renders and answers its checks.

use ely_logistics::{WorkerAssignmentEvent, worker_assignment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(worker_assignment().zones(vec!["PICK".into(), "PACK".into()]).crew(vec!["ANA".into(), "BO".into()]).assigned(vec![1, 2]).on_assign(move |e: &WorkerAssignmentEvent| { let WorkerAssignmentEvent::Assign(p, z) = e; said.set(format!("assign {p} {z}").into()) })))
}

#[test]
fn worker_assignment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:assign 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:assign 1 1", app.screen().texts());
}
