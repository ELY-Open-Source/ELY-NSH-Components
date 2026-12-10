//! 1088 TeamDetail: generated from compose; renders and answers its checks.

use ely_saas::{team_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(team_detail().name("Design").members(vec!["Ana".into()]).projects(vec!["Website".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn team_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROJECTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
    assert!(app.screen().matches("text:WEBSITE").unwrap(), "missing {}; on screen: {:?}", "text:WEBSITE", app.screen().texts());
}
