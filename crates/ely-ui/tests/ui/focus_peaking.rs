//! 1451 FocusPeaking: generated from compose; renders and answers its checks.

use ely_video::{focus_peaking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(focus_peaking().checked(true).on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn focus_peaking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 2").unwrap(), "missing {}; on screen: {:?}", "text:said:level 2", app.screen().texts());
}
