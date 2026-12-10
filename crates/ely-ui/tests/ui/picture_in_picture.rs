//! 1500 PictureInPicture: generated from compose; renders and answers its checks.

use ely_video::{picture_in_picture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(picture_in_picture().name("Guest").share(25.0).on_close(move || said.set("close".into())))))
}

#[test]
fn picture_in_picture_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Close PiP/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}
