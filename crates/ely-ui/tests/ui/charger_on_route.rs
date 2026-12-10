//! 1646 ChargerOnRoute: generated from compose; renders and answers its checks.

use ely_car::{charger_on_route};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charger_on_route().names(vec!["Leigh Delamere".into()]).reach(vec!["13:10".into()]))))
}

#[test]
fn charger_on_route_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/leigh delamere/i").unwrap(), "missing {}; on screen: {:?}", "text:/leigh delamere/i", app.screen().texts());
}
