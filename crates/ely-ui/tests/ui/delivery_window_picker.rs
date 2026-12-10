//! 0790 DeliveryWindowPicker: generated from compose; renders and answers its checks.

use ely_logistics::{DeliveryWindowPickerEvent, delivery_window_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_window_picker().days(vec!["MON".into()]).windows(vec!["08-12".into(), "17-21".into()]).fees(vec![0.0, 49.0]).currency("NOK").on_choose(move |e: &DeliveryWindowPickerEvent| { let DeliveryWindowPickerEvent::Choose(d, w) = e; said.set(format!("choose {d} {w}").into()) })))
}

#[test]
fn delivery_window_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Window fee 0.00 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Window fee 0.00 NOK", app.screen().texts());
    app.press("text:CONFIRM WINDOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 0 0", app.screen().texts());
}
