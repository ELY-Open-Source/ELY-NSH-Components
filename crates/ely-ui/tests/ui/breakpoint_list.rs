//! 1263 BreakpointList: generated from compose; renders and answers its checks.

use ely_devtools::{breakpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(breakpoint_list().places(vec!["a.rs:4".into(), "b.rs:9".into()]).conditions(vec!["".into(), "".into()]).enabled(vec!["a.rs:4".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.join(",")).into())))))
}

#[test]
fn breakpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:b.rs:9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on a.rs:4,b.rs:9").unwrap(), "missing {}; on screen: {:?}", "text:said:on a.rs:4,b.rs:9", app.screen().texts());
}
