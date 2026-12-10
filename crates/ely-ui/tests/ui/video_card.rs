//! 1976 VideoCard: generated from compose; renders and answers its checks.

use ely_media::{video_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_card().title("Kites").channel("Sky").on_more(move || said.set("more".into())))))
}

#[test]
fn video_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Video options").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
