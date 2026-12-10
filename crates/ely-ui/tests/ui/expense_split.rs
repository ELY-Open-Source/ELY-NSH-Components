//! 1829 ExpenseSplit: generated from compose; renders and answers its checks.

use ely_travel::{expense_split};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(expense_split().people(vec!["Ana".into(), "Ben".into()]).paid(vec![30.0, 10.0]))))
}

#[test]
fn expense_split_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+10\\.00/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+10\\.00/", app.screen().texts());
}
