//! 1465 DrawOnFrame: generated from compose; renders and answers its checks.

use ely_video::{draw_on_frame};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(draw_on_frame().on_attach(move |n: &u32| said.set(format!("attach {n}").into())))))
}

#[test]
fn draw_on_frame_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ATTACH FRAME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:attach 0").unwrap(), "missing {}; on screen: {:?}", "text:said:attach 0", app.screen().texts());
}
