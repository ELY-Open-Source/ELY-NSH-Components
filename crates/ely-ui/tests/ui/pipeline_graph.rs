//! 1178 PipelineGraph: generated from compose; renders and answers its checks.

use ely_devtools::{pipeline_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_graph().stages(vec!["Build".into(), "Test".into()]).jobs(vec!["compile".into(), "unit".into()]).lanes(vec![0, 1]).states(vec![0, 1]).on_job(move |i: &u32| said.set(format!("job {i}").into())))))
}

#[test]
fn pipeline_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:job 1").unwrap(), "missing {}; on screen: {:?}", "text:said:job 1", app.screen().texts());
}
