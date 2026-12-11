//! 2513 ParkFacilities: generated from compose; renders and answers its checks.

use ely_gov::{park_facilities};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(park_facilities().parks(vec!["Riverside Park".into(), "Hill Park".into()]).facilities(vec![vec!["Playground".into()], vec!["Tennis courts".into()]]).hours(vec![vec!["06-22".into()], vec!["08-21".into()]]).on_park(move |i: &u32| said.set(format!("park {i}").into())))))
}

#[test]
fn park_facilities_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Playground$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Playground$/i", app.screen().texts());
    app.press("text:/^Hill Park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Tennis courts$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Tennis courts$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:park 1").unwrap(), "missing {}; on screen: {:?}", "text:said:park 1", app.screen().texts());
}
