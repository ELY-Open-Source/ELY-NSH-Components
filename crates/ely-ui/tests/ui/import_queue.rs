//! 1429 ImportQueue: generated from compose; renders and answers its checks.

use ely_video::{import_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(import_queue().files(vec!["A002.mov".into()]).sizes(vec![4000000.0]).dates(vec!["Nov 2".into()]).on_start(move || said.set("start".into())))))
}

#[test]
fn import_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IMPORT ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
