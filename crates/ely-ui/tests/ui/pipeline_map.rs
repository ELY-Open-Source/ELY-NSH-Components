//! 2399 PipelineMap: generated from compose; renders and answers its checks.

use ely_energy::{pipeline_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pipeline_map().segments(vec!["North leg".into()]).lengths(vec![84]).stations(vec!["CS-2".into()]).pressures(vec!["71.4 bar".into()]))))
}

#[test]
fn pipeline_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:71.4 bar").unwrap(), "missing {}; on screen: {:?}", "text:71.4 bar", app.screen().texts());
}
