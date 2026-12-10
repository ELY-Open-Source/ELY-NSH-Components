//! 1330 RecorderPanel: generated from compose; renders and answers its checks.

use ely_audio::{recorder_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recorder_panel().take("Take 3").inputs(vec!["In 1".into()]).levels(vec![-18.0]).on_stop(move || said.set("stop".into())))))
}

#[test]
fn recorder_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/take 3/i").unwrap(), "missing {}; on screen: {:?}", "text:/take 3/i", app.screen().texts());
}
