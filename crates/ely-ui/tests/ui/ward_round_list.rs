//! 0864 WardRoundList: generated from compose; renders and answers its checks.

use ely_medical::{ward_round_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ward_round_list().patients(vec!["4A-01 Lie".into(), "4A-02 Berg".into()]).issues(vec!["Fever".into(), "Pain".into()]).acuity(vec![1, 3])))
}

#[test]
fn ward_round_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4A-02 BERG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:4A-01 LIE").unwrap(), "missing {}; on screen: {:?}", "text:4A-01 LIE", app.screen().texts());
}
