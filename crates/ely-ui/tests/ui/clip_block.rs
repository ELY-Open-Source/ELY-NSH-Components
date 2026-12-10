//! 1276 ClipBlock: generated from compose; renders and answers its checks.

use ely_audio::{clip_block};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(clip_block().name("Hook").start(5).length(4).levels(vec![0.2, 0.9, 0.4]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn clip_block_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPLIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
