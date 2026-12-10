//! 1797 GuestCountPicker: generated from compose; renders and answers its checks.

use ely_travel::{guest_count_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_count_picker().adults(2.0).rooms(1.0))))
}

#[test]
fn guest_count_picker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^2/").unwrap(), "missing {}; on screen: {:?}", "text:/^2/", app.screen().texts());
}
