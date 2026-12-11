//! 2546 AgentRunTimeline: generated from compose; renders and answers its checks.

use ely_ai::{agent_run_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(agent_run_timeline().run("Run 42").elapsed("1:12").steps(vec!["Plan".into(), "Search".into()]).times(vec!["09:00".into(), "09:01".into()]).details(vec!["".into(), "".into()]).current(1).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn agent_run_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Plan$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
    assert!(app.screen().matches("text:/Run 42/i").unwrap(), "missing {}; on screen: {:?}", "text:/Run 42/i", app.screen().texts());
}
