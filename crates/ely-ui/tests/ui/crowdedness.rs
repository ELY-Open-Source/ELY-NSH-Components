//! 1759 Crowdedness: generated from compose; renders and answers its checks.

use ely_travel::{crowdedness};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crowdedness().carriages(vec!["Coach A".into(), "Coach B".into()]).values(vec![80.0, 20.0]))))
}

#[test]
fn crowdedness_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/coach b/i").unwrap(), "missing {}; on screen: {:?}", "text:/coach b/i", app.screen().texts());
}
