//! 1763 WalkingSegment: generated from compose; renders and answers its checks.

use ely_travel::{walking_segment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(walking_segment().turns(vec!["Right at the bakery".into()]))))
}

#[test]
fn walking_segment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/right at the bakery/i").unwrap(), "missing {}; on screen: {:?}", "text:/right at the bakery/i", app.screen().texts());
}
