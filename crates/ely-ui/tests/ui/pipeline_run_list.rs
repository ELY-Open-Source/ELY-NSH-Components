//! 1179 PipelineRunList: generated from compose; renders and answers its checks.

use ely_devtools::{pipeline_run_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_run_list().names(vec!["#41".into(), "#42".into()]).branches(vec!["main".into(), "dev".into()]).states(vec![0, 1]).minutes(vec![4.0, 6.5]).on_open(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn pipeline_run_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:#41").unwrap(), "still shows {}; on screen: {:?}", "text:#41", app.screen().texts());
    app.press("text:#42").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 1").unwrap(), "missing {}; on screen: {:?}", "text:said:run 1", app.screen().texts());
}
