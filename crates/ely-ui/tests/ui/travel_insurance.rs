//! 1837 TravelInsurance: generated from compose; renders and answers its checks.

use ely_travel::{travel_insurance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_insurance().policy("Atlas Travel Cover").on_claim(move || said.set("claim".into())))))
}

#[test]
fn travel_insurance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim").unwrap(), "missing {}; on screen: {:?}", "text:said:claim", app.screen().texts());
}
