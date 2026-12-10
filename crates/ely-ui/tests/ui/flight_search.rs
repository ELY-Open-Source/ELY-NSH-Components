//! 1786 FlightSearch: generated from compose; renders and answers its checks.

use ely_travel::{flight_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_search().airports(vec!["LHR".into(), "JFK".into()]).on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn flight_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Swap origin and destination/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEARCH FLIGHTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search JFK > LHR").unwrap(), "missing {}; on screen: {:?}", "text:said:search JFK > LHR", app.screen().texts());
}
