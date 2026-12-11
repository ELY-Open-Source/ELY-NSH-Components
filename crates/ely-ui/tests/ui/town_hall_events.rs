//! 2525 TownHallEvents: generated from compose; renders and answers its checks.

use ely_gov::{TownHallEventsEvent, town_hall_events};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(town_hall_events().meetings(vec!["Park plan hearing".into(), "Budget forum".into()]).dates(vec!["Dec 12 19:00".into(), "Dec 18 18:30".into()]).places(vec!["City Hall".into(), "Library".into()]).on_going(move |e: &TownHallEventsEvent| { let TownHallEventsEvent::Going(i, b) = e; said.set(format!("going {i} {b}").into()) }))))
}

#[test]
fn town_hall_events_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Budget forum$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ATTENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:going 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:going 1 true", app.screen().texts());
}
