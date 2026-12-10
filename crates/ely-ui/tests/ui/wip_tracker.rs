//! 2233 WipTracker: generated from compose; renders and answers its checks.

use ely_industry::{wip_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wip_tracker().operations(vec!["Cut".into(), "Bend".into()]).units(vec![120.0, 80.0]).aging(3))))
}

#[test]
fn wip_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Aging WIP lots/i").unwrap(), "missing {}; on screen: {:?}", "label:/Aging WIP lots/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Bend$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Bend$/i", app.screen().texts());
}
