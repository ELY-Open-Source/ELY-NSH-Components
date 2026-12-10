//! 1238 ClusterOverview: generated from compose; renders and answers its checks.

use ely_devtools::{cluster_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(cluster_overview().version("1.31").nodes(vec!["node-a".into(), "node-b".into()]).cpu(vec![40.0, 60.0]).memory(vec![50.0, 70.0]).pods(vec![30.0, 90.0]))))
}

#[test]
fn cluster_overview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.31").unwrap(), "missing {}; on screen: {:?}", "text:1.31", app.screen().texts());
    assert!(app.screen().matches("text:/node-b/i").unwrap(), "missing {}; on screen: {:?}", "text:/node-b/i", app.screen().texts());
}
