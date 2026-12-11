//! 2487 CorridorTravelTime: generated from compose; renders and answers its checks.

use ely_gov::{corridor_travel_time};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(corridor_travel_time().corridors(vec!["Ring Rd".into()]).now(vec![34.0]).usual(vec![22.0]).samples(vec![vec![20.0, 34.0]]).on_select(move |i: &u32| said.set(format!("corridor {i}").into())))))
}

#[test]
fn corridor_travel_time_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+12").unwrap(), "missing {}; on screen: {:?}", "text:+12", app.screen().texts());
    app.press("text:/^Ring Rd$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:corridor 0").unwrap(), "missing {}; on screen: {:?}", "text:said:corridor 0", app.screen().texts());
}
