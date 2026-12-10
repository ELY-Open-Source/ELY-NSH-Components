//! 1021 DormAssignment: generated from compose; renders and answers its checks.

use ely_education::{dorm_assignment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dorm_assignment().facts(vec!["North Hall".into(), "214".into()]).roommates(vec!["Ana".into()]).statuses(vec![3]).on_change(move || said.set("change".into()))))
}

#[test]
fn dorm_assignment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:North Hall").unwrap(), "missing {}; on screen: {:?}", "text:North Hall", app.screen().texts());
    app.press("text:REQUEST SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}
