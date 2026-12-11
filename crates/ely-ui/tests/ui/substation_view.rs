//! 2300 SubstationView: generated from compose; renders and answers its checks.

use ely_energy::{substation_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(substation_view().name("Harbor").readings(vec!["412 MW".into()]).rows(vec![vec!["Bay 1".into(), "Closed".into(), "64%".into()]]).depths(vec![0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn substation_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412 MW").unwrap(), "missing {}; on screen: {:?}", "text:412 MW", app.screen().texts());
    app.press("text:/^Bay 1$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
