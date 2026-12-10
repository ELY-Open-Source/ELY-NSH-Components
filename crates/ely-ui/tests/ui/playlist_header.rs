//! 1375 PlaylistHeader: generated from compose; renders and answers its checks.

use ely_audio::{playlist_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playlist_header().name("Late Shift").about("By Ana").facts(vec!["24".into(), "1 h 32 min".into(), "312".into()]).on_action(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn playlist_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHUFFLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
