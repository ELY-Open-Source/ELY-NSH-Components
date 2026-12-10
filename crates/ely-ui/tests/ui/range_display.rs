//! 1618 RangeDisplay: generated from compose; renders and answers its checks.

use ely_car::{range_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(range_display().range(342.0).charge(68.0))))
}

#[test]
fn range_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/342/").unwrap(), "missing {}; on screen: {:?}", "text:/342/", app.screen().texts());
}
