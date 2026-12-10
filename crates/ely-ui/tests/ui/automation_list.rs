//! 1577 AutomationList: generated from compose; renders and answers its checks.

use ely_home::{automation_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_list().names(vec!["Lights at sunset".into()]).triggers(vec!["Sunset".into()]))))
}

#[test]
fn automation_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/lights at sunset/i").unwrap(), "missing {}; on screen: {:?}", "text:/lights at sunset/i", app.screen().texts());
}
