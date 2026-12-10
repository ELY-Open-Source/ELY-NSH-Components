//! 1992 AutoplayToggle: generated from compose; renders and answers its checks.

use ely_media::{autoplay_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(autoplay_toggle().autoplay(true).title("Gulls").seconds(5).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn autoplay_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
