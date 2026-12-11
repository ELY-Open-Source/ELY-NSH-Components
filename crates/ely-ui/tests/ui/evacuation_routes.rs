//! 2455 EvacuationRoutes: generated from compose; renders and answers its checks.

use ely_gov::{evacuation_routes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_routes().routes(vec!["Route A".into(), "Route B".into()]).times(vec!["8 min".into(), "12 min".into()]).states(vec![0, 2]).turns(vec![vec!["Left on Elm".into()], vec!["Up the hill".into()]]).on_choose(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_routes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Left on Elm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Left on Elm$/i", app.screen().texts());
    app.press("text:/^Route B$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Up the hill$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Up the hill$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:route 1").unwrap(), "missing {}; on screen: {:?}", "text:said:route 1", app.screen().texts());
}
