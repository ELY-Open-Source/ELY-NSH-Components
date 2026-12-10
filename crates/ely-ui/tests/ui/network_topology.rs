//! 1250 NetworkTopology: generated from compose; renders and answers its checks.

use ely_devtools::{network_topology};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(network_topology().names(vec!["vpc-main".into(), "subnet-a".into(), "web-1".into()]).depths(vec![0, 1, 2]).cidrs(vec!["10.0.0.0/16".into(), "10.0.1.0/24".into(), "10.0.1.4".into()]).zones(vec!["".into(), "eu-1a".into(), "eu-1a".into()]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn network_topology_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10.0.0.0/16").unwrap(), "missing {}; on screen: {:?}", "text:10.0.0.0/16", app.screen().texts());
    assert!(app.screen().matches("text:10.0.1.4").unwrap(), "missing {}; on screen: {:?}", "text:10.0.1.4", app.screen().texts());
}
