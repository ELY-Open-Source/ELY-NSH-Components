//! 2273 EvacuationMap: generated from compose; renders and answers its checks.

use ely_industry::{evacuation_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_map().figures(vec!["12".into(), "140".into(), "3".into()]).exits(vec!["Gate A".into()]).distances(vec!["40 m".into()]).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Gate A$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:route 0").unwrap(), "missing {}; on screen: {:?}", "text:said:route 0", app.screen().texts());
}
