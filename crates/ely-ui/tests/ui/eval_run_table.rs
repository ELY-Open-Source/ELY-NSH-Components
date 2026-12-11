//! 2589 EvalRunTable: generated from compose; renders and answers its checks.

use ely_ai::{eval_run_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eval_run_table().score("0.84").delta("+0.03").trend(vec![0.8, 0.84]).rows(vec![vec!["R-12".into(), "Atlas".into(), "0.84".into(), "91%".into(), "May 9".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn eval_run_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:R-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
