//! 1861 UnreadDivider: generated from compose; renders and answers its checks.

use ely_social::{unread_divider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unread_divider().count(4).on_read(move || said.set("read".into())))))
}

#[test]
fn unread_divider_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MARK AS READ").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:read").unwrap(), "missing {}; on screen: {:?}", "text:said:read", app.screen().texts());
}
