//! 2263 AlarmAcknowledge: generated from compose; renders and answers its checks.

use ely_industry::{alarm_acknowledge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_acknowledge().alarms(vec!["TI-201 High".into(), "PT-114 Low".into()]).times(vec!["10:42".into(), "10:44".into()]))))
}

#[test]
fn alarm_acknowledge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
    app.press("label:PT-114 Low").unwrap();
    assert!(app.settle(), "the app never settled");
}
