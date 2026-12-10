//! 0955 BreakoutRooms: generated from compose; renders and answers its checks.

use ely_education::{breakout_rooms};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breakout_rooms().rooms(vec!["Room A".into(), "Room B".into()]).students(vec!["Omar".into(), "Lina".into()]).lanes(vec![0, 1]).minutes(15.0).on_open(move |m: &f64| said.set(format!("open {m}").into()))))
}

#[test]
fn breakout_rooms_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN ROOMS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 15").unwrap(), "missing {}; on screen: {:?}", "text:said:open 15", app.screen().texts());
}
