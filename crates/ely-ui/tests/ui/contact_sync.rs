//! 1951 ContactSync: generated from compose; renders and answers its checks.

use ely_social::{contact_sync};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contact_sync().checked(true).on_sync(move || said.set("sync".into())))))
}

#[test]
fn contact_sync_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync").unwrap(), "missing {}; on screen: {:?}", "text:said:sync", app.screen().texts());
}
