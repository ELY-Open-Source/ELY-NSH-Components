//! 1246 StorageBucketBrowser: generated from compose; renders and answers its checks.

use ely_devtools::{storage_bucket_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(storage_bucket_browser().buckets(vec!["assets".into()]).used(0.42).path(vec!["assets".into()]).folders(vec!["img".into()]).rows(vec![vec!["logo.svg".into(), "2048".into(), "1 Dec".into(), "svg".into()]]).on_upload(move || said.set("upload".into())))))
}

#[test]
fn storage_bucket_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD OBJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}
