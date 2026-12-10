//! 0607 WishlistButton: generated from compose; renders and answers its checks.

use ely_commerce::{wishlist_button};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(wishlist_button().count(12).on_change(move |v: &bool| said.set(format!("saved {v}").into()))))
}

#[test]
fn wishlist_button_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("text:SAVE").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:saved true").unwrap(), "missing {}; on screen: {:?}", "text:said:saved true", app.screen().texts());
}
