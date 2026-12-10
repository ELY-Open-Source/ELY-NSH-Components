//! 1418 LowerThird: generated from compose; renders and answers its checks.

use ely_video::{lower_third};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lower_third().name("Ines Okafor").role("Harbour master").seconds(5.0).on_entry(move |i: &u32| said.set(format!("entry {i}").into())))))
}

#[test]
fn lower_third_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ines okafor/i").unwrap(), "missing {}; on screen: {:?}", "text:/ines okafor/i", app.screen().texts());
    app.press("text:WIPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:entry 1").unwrap(), "missing {}; on screen: {:?}", "text:said:entry 1", app.screen().texts());
}
