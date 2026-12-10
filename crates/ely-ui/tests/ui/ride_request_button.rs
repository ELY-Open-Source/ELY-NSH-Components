//! 1733 RideRequestButton: generated from compose; renders and answers its checks.

use ely_travel::{ride_request_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_request_button().fare("£14").on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn ride_request_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Cancel ride request/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
