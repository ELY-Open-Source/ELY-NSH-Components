//! 1488 LiveChatOverlay: generated from compose; renders and answers its checks.

use ely_video::{live_chat_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_chat_overlay().authors(vec!["mira".into()]).messages(vec!["Hello from Oslo".into()]).on_slow(move |v: &bool| said.set(format!("slow {v}").into())))))
}

#[test]
fn live_chat_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/hello from oslo/i").unwrap(), "missing {}; on screen: {:?}", "text:/hello from oslo/i", app.screen().texts());
    app.press("text:SLOW MODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:slow true").unwrap(), "missing {}; on screen: {:?}", "text:said:slow true", app.screen().texts());
}
