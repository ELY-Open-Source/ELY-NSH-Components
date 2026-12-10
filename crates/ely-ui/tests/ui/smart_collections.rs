//! 1432 SmartCollections: generated from compose; renders and answers its checks.

use ely_video::{smart_collections};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_collections().collections(vec!["Golden hour".into()]).counts(vec!["24 clips".into()]).fields(vec!["Rating".into(), "Camera".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn smart_collections_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/golden hour/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
