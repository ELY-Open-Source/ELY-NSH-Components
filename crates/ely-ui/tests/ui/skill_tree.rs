//! 1027 SkillTree: generated from compose; renders and answers its checks.

use ely_education::{skill_tree};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(skill_tree().skills(vec!["Counting".into(), "Adding".into()]).parents(vec![0, 0]).locked(vec![1])))
}

#[test]
fn skill_tree_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SKILL TREE").unwrap(), "missing {}; on screen: {:?}", "text:SKILL TREE", app.screen().texts());
}
