//! 1636 RouteOverview: generated from compose; renders and answers its checks.

use ely_car::{route_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(route_overview().figures(vec!["42 min".into(), "38 km".into(), "14:32".into()]).roads(vec!["A40".into()]).lengths(vec!["12 km".into()]).on_start(move || said.set("start".into())))))
}

#[test]
fn route_overview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
