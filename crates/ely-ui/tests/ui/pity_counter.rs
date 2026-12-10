//! 2155 PityCounter: generated from compose; renders and answers its checks.

use ely_game::{pity_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pity_counter().pulls(70).hard(90).soft(74))))
}

#[test]
fn pity_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Guaranteed drop/").unwrap(), "missing {}; on screen: {:?}", "label:/Guaranteed drop/", app.screen().texts());
    assert!(app.screen().matches("text:/4/").unwrap(), "missing {}; on screen: {:?}", "text:/4/", app.screen().texts());
}
