//! 2011 QueueUpNext: generated from compose; renders and answers its checks.

use ely_media::{queue_up_next};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_up_next().titles(vec!["Tides".into(), "Reefs".into()]).on_up(move |i: &u32| said.set(format!("up {i}").into())))))
}

#[test]
fn queue_up_next_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Move up in queue >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:up 1").unwrap(), "missing {}; on screen: {:?}", "text:said:up 1", app.screen().texts());
}
