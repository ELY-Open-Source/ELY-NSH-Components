//! 1180 JobLogViewer: generated from compose; renders and answers its checks.

use ely_devtools::{job_log_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(job_log_viewer().steps(vec!["Checkout".into(), "Build".into()]).states(vec![0, 2]).logs(vec!["INFO: cloned".into(), "ERROR: link failed".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn job_log_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}
