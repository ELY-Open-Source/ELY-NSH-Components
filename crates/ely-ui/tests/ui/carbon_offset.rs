//! 1842 CarbonOffset: generated from compose; renders and answers its checks.

use ely_travel::{carbon_offset};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(carbon_offset().tonnes(1.2).on_offset(move |i: &u32| said.set(format!("offset {i}").into())))))
}

#[test]
fn carbon_offset_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFFSET TRIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offset 0").unwrap(), "missing {}; on screen: {:?}", "text:said:offset 0", app.screen().texts());
}
