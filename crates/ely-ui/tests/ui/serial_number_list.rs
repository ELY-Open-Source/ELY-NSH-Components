//! 0744 SerialNumberList: generated from compose; renders and answers its checks.

use ely_logistics::{serial_number_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(serial_number_list().serials(vec!["SN-0042".into()]).expected(3)))
}

#[test]
fn serial_number_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SN-0042").unwrap(), "missing {}; on screen: {:?}", "text:SN-0042", app.screen().texts());
}
