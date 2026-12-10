//! 1484 BitrateGraph: generated from compose; renders and answers its checks.

use ely_video::{bitrate_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bitrate_graph().rates(vec![5800.0, 6020.0]).ticks(vec!["-1 min".into(), "now".into()]).target(6000.0))))
}

#[test]
fn bitrate_graph_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/6020/").unwrap(), "missing {}; on screen: {:?}", "label:/6020/", app.screen().texts());
}
