//! 2261 AlarmList: generated from compose; renders and answers its checks.

use ely_industry::{alarm_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_list().rows(vec![vec!["10:42".into(), "TI-201".into(), "High temperature".into(), "High".into(), "Active".into()]]).counts(vec!["3".into(), "1".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn alarm_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TI-201").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
