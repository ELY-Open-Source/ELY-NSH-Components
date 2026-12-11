//! 2596 FineTuneJob: generated from compose; renders and answers its checks.

use ely_ai::{fine_tune_job};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fine_tune_job().stage(2).progress(40.0).steps(vec!["100".into(), "200".into()]).train(vec![1.2, 0.9]).valid(vec![1.3, 1.0]).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn fine_tune_job_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL JOB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
