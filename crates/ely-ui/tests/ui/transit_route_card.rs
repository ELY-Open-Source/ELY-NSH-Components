//! 1748 TransitRouteCard: generated from compose; renders and answers its checks.

use ely_travel::{transit_route_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_route_card().times("08:12 – 08:49").on_go(move || said.set("go".into())))))
}

#[test]
fn transit_route_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}
