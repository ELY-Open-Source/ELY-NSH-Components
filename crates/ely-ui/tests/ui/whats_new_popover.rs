//! 1142 WhatsNewPopover: generated from compose; renders and answers its checks.

use ely_saas::{whats_new_popover};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(whats_new_popover().titles(vec!["Dark mode".into()]).dates(vec!["2 Dec".into()]).unseen(1).on_seen(move || said.set("seen".into()))))
}

#[test]
fn whats_new_popover_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WHAT'S NEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seen").unwrap(), "missing {}; on screen: {:?}", "text:said:seen", app.screen().texts());
    assert!(app.screen().matches("text:DARK MODE").unwrap(), "missing {}; on screen: {:?}", "text:DARK MODE", app.screen().texts());
}
