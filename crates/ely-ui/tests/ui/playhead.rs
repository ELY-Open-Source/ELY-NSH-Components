//! 1391 Playhead: generated from compose; renders and answers its checks.

use ely_video::{playhead};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playhead().at(10.0).duration(60.0).fps(25.0).on_seek(move |s: &f64| said.set(format!("seek {s:.2}").into())))))
}

#[test]
fn playhead_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:00:10:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:00:10:00/", app.screen().texts());
    app.press("text:+1 FRAME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 10.04").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 10.04", app.screen().texts());
}
