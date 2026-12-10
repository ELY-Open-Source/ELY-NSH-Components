//! 1962 InlineGallery: generated from compose; renders and answers its checks.

use ely_media::{inline_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inline_gallery().title("Storm").images(vec!["a.png".into(), "b.png".into()]).captions(vec!["Pier".into(), "Wall".into()]))))
}

#[test]
fn inline_gallery_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}
