//! 1544 TwoWayTalk: generated from compose; renders and answers its checks.

use ely_home::{two_way_talk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_way_talk().name("Front door").on_end(move || said.set("end".into())))))
}

#[test]
fn two_way_talk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/End/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
