//! 2550 TaskProgressList: generated from compose; renders and answers its checks.

use ely_ai::{task_progress_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_progress_list().tasks(vec!["Read inbox".into(), "Draft reply".into()]).progress(vec![100.0, 40.0]).states(vec![2, 1]))))
}

#[test]
fn task_progress_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Draft reply/i").unwrap(), "missing {}; on screen: {:?}", "text:/Draft reply/i", app.screen().texts());
    assert!(app.screen().matches("text:RUNNING >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:RUNNING >> nth=0", app.screen().texts());
}
