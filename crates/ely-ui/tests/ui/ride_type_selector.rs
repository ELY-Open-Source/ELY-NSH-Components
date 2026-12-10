//! 1731 RideTypeSelector: generated from compose; renders and answers its checks.

use ely_travel::{ride_type_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_type_selector().types(vec!["Saver".into(), "Comfort".into()]).on_change(move |i: &u32| said.set(format!("type {i}").into())))))
}

#[test]
fn ride_type_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/comfort/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:type 1").unwrap(), "missing {}; on screen: {:?}", "text:said:type 1", app.screen().texts());
}
