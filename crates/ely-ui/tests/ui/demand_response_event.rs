//! 2314 DemandResponseEvent: generated from compose; renders and answers its checks.

use ely_energy::{demand_response_event};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_response_event().title("Peak shave").checked(true).on_join(move |b: &bool| said.set(format!("join {b}").into())))))
}

#[test]
fn demand_response_event_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Participate in event").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join false").unwrap(), "missing {}; on screen: {:?}", "text:said:join false", app.screen().texts());
}
