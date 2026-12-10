//! 1274 TrackHeader: generated from compose; renders and answers its checks.

use ely_audio::{track_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(track_header().name("Drums").volume(0.8).on_key(move |e: &ely_audio::TrackHeaderEvent| { if let ely_audio::TrackHeaderEvent::Key(k, on) = e { said.set(format!("key {k} {on}").into()) } }))))
}

#[test]
fn track_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DRUMS").unwrap(), "missing {}; on screen: {:?}", "text:DRUMS", app.screen().texts());
    app.press("text:SOLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1 true", app.screen().texts());
}
