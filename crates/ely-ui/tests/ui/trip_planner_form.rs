//! 1766 TripPlannerForm: generated from compose; renders and answers its checks.

use ely_travel::{trip_planner_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_planner_form().from("Kings Cross").to("Airport").on_plan(move |v: &String| said.set(format!("plan {v}").into())))))
}

#[test]
fn trip_planner_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Swap start and end/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLAN ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plan Airport > Kings Cross").unwrap(), "missing {}; on screen: {:?}", "text:said:plan Airport > Kings Cross", app.screen().texts());
}
