//! 2024 TrafficSources: generated from compose; renders and answers its checks.

use ely_media::{traffic_sources};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_sources().sources(vec!["Search".into(), "Direct".into()]).views(vec![600.0, 400.0]))))
}

#[test]
fn traffic_sources_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1000/").unwrap(), "missing {}; on screen: {:?}", "text:/1000/", app.screen().texts());
}
