//! 1967 SectionFront: generated from compose; renders and answers its checks.

use ely_media::{section_front};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(section_front().title("Science").desks(vec!["Space".into(), "Health".into()]).on_desk(move |i: &u32| said.set(format!("desk {i}").into())))))
}

#[test]
fn section_front_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HEALTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:desk 1").unwrap(), "missing {}; on screen: {:?}", "text:said:desk 1", app.screen().texts());
}
