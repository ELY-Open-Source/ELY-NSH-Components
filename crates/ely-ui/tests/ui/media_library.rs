//! 2056 MediaLibrary: generated from compose; renders and answers its checks.

use ely_media::{media_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_library().on_kind(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn media_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIDEO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kinds 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kinds 1", app.screen().texts());
}
