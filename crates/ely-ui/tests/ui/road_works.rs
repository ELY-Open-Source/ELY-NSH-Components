//! 2483 RoadWorks: generated from compose; renders and answers its checks.

use ely_gov::{road_works};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(road_works().works(vec!["Resurface Elm Rd".into()]).dates(vec!["Dec 1-14".into()]).detours(vec!["Via Oak St".into()]).closures(1).on_detours(move || said.set("detours".into())))))
}

#[test]
fn road_works_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Resurface Elm Rd$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Resurface Elm Rd$/i", app.screen().texts());
    app.press("text:VIEW DETOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:detours").unwrap(), "missing {}; on screen: {:?}", "text:said:detours", app.screen().texts());
}
