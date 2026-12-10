//! 1439 RelinkMedia: generated from compose; renders and answers its checks.

use ely_video::{relink_media};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relink_media().missing(vec!["A003.mov".into()]).folder("/Volumes/Raid").on_relink(move || said.set("relink".into())))))
}

#[test]
fn relink_media_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A003.mov").unwrap(), "missing {}; on screen: {:?}", "text:A003.mov", app.screen().texts());
    app.press("text:RELINK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:relink").unwrap(), "missing {}; on screen: {:?}", "text:said:relink", app.screen().texts());
}
