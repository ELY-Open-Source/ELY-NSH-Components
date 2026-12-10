//! 1974 TopicFollow: generated from compose; renders and answers its checks.

use ely_media::{topic_follow};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(topic_follow().topics(vec!["Space".into(), "Rail".into()]).on_change(move |v: &Vec<String>| said.set(format!("follow {}", v.len()).into())))))
}

#[test]
fn topic_follow_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("text:RAIL").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:follow 1").unwrap(), "missing {}; on screen: {:?}", "text:said:follow 1", app.screen().texts());
}
