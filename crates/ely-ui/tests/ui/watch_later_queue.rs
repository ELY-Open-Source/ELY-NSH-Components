//! 1988 WatchLaterQueue: generated from compose; renders and answers its checks.

use ely_media::{watch_later_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(watch_later_queue().titles(vec!["Kites".into()]).on_play_all(move || said.set("all".into())))))
}

#[test]
fn watch_later_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
