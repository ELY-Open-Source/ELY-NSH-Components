//! 1007 TimetableGrid: generated from compose; renders and answers its checks.

use ely_education::{timetable_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(timetable_grid().classes(vec!["7A".into(), "7B".into()]).periods(vec!["1 · 08:30".into()]).cells(vec![vec![vec!["Maths 12".into()]], vec![vec!["Art 3".into()]]]).on_select(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn timetable_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Maths 12").unwrap(), "missing {}; on screen: {:?}", "text:Maths 12", app.screen().texts());
    app.press("text:Maths 12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 0").unwrap(), "missing {}; on screen: {:?}", "text:said:period 0", app.screen().texts());
}
