//! 2465 CommunicationLog: generated from compose; renders and answers its checks.

use ely_gov::{communication_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(communication_log().rows(vec![vec!["09:02".into(), "Command".into(), "Unit 7".into(), "CH 2".into(), "Hold the bridge".into()], vec!["09:05".into(), "Unit 3".into(), "Command".into(), "CH 1".into(), "Road clear".into()]]).on_select(move |i: &u32| said.set(format!("message {i}").into())))))
}

#[test]
fn communication_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hold the bridge$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hold the bridge$/i", app.screen().texts());
    app.press("text:/^Road clear$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message 1").unwrap(), "missing {}; on screen: {:?}", "text:said:message 1", app.screen().texts());
}
