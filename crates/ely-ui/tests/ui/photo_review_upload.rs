//! 0658 PhotoReviewUpload: generated from compose; renders and answers its checks.

use ely_commerce::{photo_review_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_review_upload().files(vec!["DESK.JPG".into()]).progress(vec![0.4]).states(vec![1])))
}

#[test]
fn photo_review_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DESK.JPG").unwrap(), "missing {}; on screen: {:?}", "text:DESK.JPG", app.screen().texts());
}
