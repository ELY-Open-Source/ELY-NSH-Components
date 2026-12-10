//! 1327 ScaleSelector: generated from compose; renders and answers its checks.

use ely_audio::{scale_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scale_selector().roots(vec!["C".into(), "D".into()]).scales(vec!["Major".into(), "Minor".into()]).steps(vec!["0 2 4 5 7 9 11".into(), "0 2 3 5 7 8 10".into()]))))
}

#[test]
fn scale_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:C D E F G A B").unwrap(), "missing {}; on screen: {:?}", "text:C D E F G A B", app.screen().texts());
}
