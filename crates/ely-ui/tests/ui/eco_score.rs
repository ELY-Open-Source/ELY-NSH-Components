//! 1573 EcoScore: generated from compose; renders and answers its checks.

use ely_home::{eco_score};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eco_score().score(0.72))))
}

#[test]
fn eco_score_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO TIPS RIGHT NOW.").unwrap(), "missing {}; on screen: {:?}", "text:NO TIPS RIGHT NOW.", app.screen().texts());
}
