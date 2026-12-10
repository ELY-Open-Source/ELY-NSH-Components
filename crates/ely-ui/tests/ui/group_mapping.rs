//! 1100 GroupMapping: generated from compose; renders and answers its checks.

use ely_saas::{group_mapping};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(group_mapping().groups(vec!["eng-all".into()]).roles(vec!["Admin".into(), "Member".into()]).mapped(vec![1]).on_add(move |e: &ely_saas::GroupMappingEvent| { if let ely_saas::GroupMappingEvent::Add(_, r) = e { said.set(format!("add {r}").into()) } }))))
}

#[test]
fn group_mapping_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:eng-all").unwrap(), "missing {}; on screen: {:?}", "text:eng-all", app.screen().texts());
    app.press("text:ADD MAPPING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0", app.screen().texts());
}
