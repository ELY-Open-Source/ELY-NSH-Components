//! 0763 RouteOptimizer: generated from compose; renders and answers its checks.

use ely_logistics::{route_optimizer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_optimizer().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00".into(), "08:40".into()]).saved(vec!["-12 KM".into(), "-18 MIN".into()]).on_apply(move || said.set("apply".into()))))
}

#[test]
fn route_optimizer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-18 MIN").unwrap(), "missing {}; on screen: {:?}", "text:-18 MIN", app.screen().texts());
    app.press("text:APPLY ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}
