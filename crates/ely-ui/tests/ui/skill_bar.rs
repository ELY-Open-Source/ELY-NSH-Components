//! 2081 SkillBar: generated from compose; renders and answers its checks.

use ely_game::{skill_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(skill_bar().skills(vec!["Dash".into(), "Ward".into()]).cooldowns(vec![4.0, 0.0]).on_cast(move |i: &u32| said.set(format!("cast {i}").into())))))
}

#[test]
fn skill_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cast 1").unwrap(), "missing {}; on screen: {:?}", "text:said:cast 1", app.screen().texts());
}
