//! 1652 OfflineMaps: generated from compose; renders and answers its checks.

use ely_car::{offline_maps};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(offline_maps().regions(vec!["Wales".into()]).sizes(vec!["420 MB".into()]).done(vec![40.0]).on_download(move |i: &u32| said.set(format!("download {i}").into())))))
}

#[test]
fn offline_maps_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOWNLOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download 0").unwrap(), "missing {}; on screen: {:?}", "text:said:download 0", app.screen().texts());
}
