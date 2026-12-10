//! 1371 QueueList: generated from compose; renders and answers its checks.

use ely_audio::{queue_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_list().tracks(vec!["A".into(), "B".into(), "C".into()]).durations(vec!["3:10".into(), "2:45".into(), "4:02".into()]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn queue_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR QUEUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
