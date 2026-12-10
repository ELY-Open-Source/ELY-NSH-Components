//! 0957 SeatingChart: generated from compose; renders and answers its checks.

use ely_education::{seating_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(seating_chart().seats(vec!["Omar".into(), "".into()]).columns(2).on_select(move |i: &u32| said.set(format!("desk {i}").into()))))
}

#[test]
fn seating_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OMAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:desk 0").unwrap(), "missing {}; on screen: {:?}", "text:said:desk 0", app.screen().texts());
}
