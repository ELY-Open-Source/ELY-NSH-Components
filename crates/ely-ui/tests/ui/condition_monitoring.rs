//! 2212 ConditionMonitoring: generated from compose; renders and answers its checks.

use ely_industry::{condition_monitoring};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_monitoring().assets(vec!["P-101A".into(), "M-7".into()]).measures(vec!["Vib".into()]).values(vec![vec![0.1], vec![0.9]]))))
}

#[test]
fn condition_monitoring_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HIGHEST PRIORITY ASSET").unwrap(), "missing {}; on screen: {:?}", "text:HIGHEST PRIORITY ASSET", app.screen().texts());
    assert!(app.screen().matches("text:/^M\\-7$/i >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:/^M\\-7$/i >> nth=1", app.screen().texts());
}
