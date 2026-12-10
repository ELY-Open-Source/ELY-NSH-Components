//! 1637 RouteOptions: generated from compose; renders and answers its checks.

use ely_car::{route_options};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(route_options().times(vec!["42 min".into()]).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn route_options_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHORTEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:route 1").unwrap(), "missing {}; on screen: {:?}", "text:said:route 1", app.screen().texts());
}
