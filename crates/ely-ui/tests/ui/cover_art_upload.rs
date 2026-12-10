//! 1384 CoverArtUpload: generated from compose; renders and answers its checks.

use ely_audio::{cover_art_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cover_art_upload().specs(vec!["3000 × 3000 px".into(), "JPG or PNG".into(), "RGB".into()]))))
}

#[test]
fn cover_art_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3000 × 3000 px").unwrap(), "missing {}; on screen: {:?}", "text:3000 × 3000 px", app.screen().texts());
}
