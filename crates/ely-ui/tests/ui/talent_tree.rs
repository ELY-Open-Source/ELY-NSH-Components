//! 2119 TalentTree: generated from compose; renders and answers its checks.

use ely_game::{talent_tree};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(talent_tree().talents(vec!["Grit".into(), "Haste".into(), "Ward".into()]).points(2).on_learn(move |i: &u32| said.set(format!("learn {i}").into())))))
}

#[test]
fn talent_tree_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HASTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:learn 1").unwrap(), "missing {}; on screen: {:?}", "text:said:learn 1", app.screen().texts());
}
