//! 2032 MediaKit: generated from compose; renders and answers its checks.

use ely_media::{media_kit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_kit().link("ely.to/kit").on_download(move || said.set("download".into())))))
}

#[test]
fn media_kit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
