//! 2348 AncillaryServices: generated from compose; renders and answers its checks.

use ely_energy::{ancillary_services};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ancillary_services().services(vec!["FCR".into()]).on_enrol(move |v: &Vec<String>| said.set(format!("enrol {}", v.len()).into())))))
}

#[test]
fn ancillary_services_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^FCR$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:enrol 1").unwrap(), "missing {}; on screen: {:?}", "text:said:enrol 1", app.screen().texts());
}
