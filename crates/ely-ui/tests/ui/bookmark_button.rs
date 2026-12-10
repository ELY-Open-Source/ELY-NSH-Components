//! 1880 BookmarkButton: generated from compose; renders and answers its checks.

use ely_social::{bookmark_button};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bookmark_button().collections(vec!["Recipes".into()]).on_save(move |v: &bool| said.set(format!("save {v}").into())))))
}

#[test]
fn bookmark_button_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("text:SAVE").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:save true").unwrap(), "missing {}; on screen: {:?}", "text:said:save true", app.screen().texts());
}
