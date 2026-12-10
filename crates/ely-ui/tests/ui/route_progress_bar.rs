//! 0796 RouteProgressBar: generated from compose; renders and answers its checks.

use ely_logistics::{route_progress_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_progress_bar().done(18).total(42).back("16:40")))
}

#[test]
fn route_progress_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24").unwrap(), "missing {}; on screen: {:?}", "text:24", app.screen().texts());
    assert!(app.screen().matches("text:16:40").unwrap(), "missing {}; on screen: {:?}", "text:16:40", app.screen().texts());
}
