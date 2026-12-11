//! 2511 StreetlightStatus: generated from compose; renders and answers its checks.

use ely_gov::{streetlight_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streetlight_status().counts(vec![4210.0, 380.0, 27.0]).faults(vec![vec!["L-1187".into(), "Elm Rd".into(), "Lamp out".into()]]).on_repair(move |i: &u32| said.set(format!("repair {i}").into())))))
}

#[test]
fn streetlight_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^L-1187$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG REPAIR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:repair 0").unwrap(), "missing {}; on screen: {:?}", "text:said:repair 0", app.screen().texts());
}
