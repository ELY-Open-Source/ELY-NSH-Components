//! 1282 LoopRegion: generated from compose; renders and answers its checks.

use ely_audio::{loop_region};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(loop_region().start(4).end(12).total(32).on_change(move |e: &ely_audio::LoopRegionEvent| { if let ely_audio::LoopRegionEvent::Change(a, b) = e { said.set(format!("loop {a} {b}").into()) } }))))
}

#[test]
fn loop_region_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HALVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:loop 4 8").unwrap(), "missing {}; on screen: {:?}", "text:said:loop 4 8", app.screen().texts());
}
