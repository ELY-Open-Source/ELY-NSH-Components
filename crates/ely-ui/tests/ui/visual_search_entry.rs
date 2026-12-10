//! 0620 VisualSearchEntry: generated from compose; renders and answers its checks.

use ely_commerce::{visual_search_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_search_entry().on_upload(move || said.set("upload".into()))))
}

#[test]
fn visual_search_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VISUAL SEARCH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:UPLOAD PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}
