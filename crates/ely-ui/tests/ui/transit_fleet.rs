//! 2477 TransitFleet: generated from compose; renders and answers its checks.

use ely_gov::{transit_fleet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_fleet().buses(vec!["Bus 1204".into(), "Bus 1388".into()]).routes(vec!["12".into(), "40".into()]).states(vec![0, 1]).delays(vec!["0 min".into(), "6 min".into()]).on_select(move |i: &u32| said.set(format!("bus {i}").into())))))
}

#[test]
fn transit_fleet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:/^Bus 1388$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Bus 1388$/i", app.screen().texts());
    app.press("text:LATE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^Bus 1388$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bus 1").unwrap(), "missing {}; on screen: {:?}", "text:said:bus 1", app.screen().texts());
}
