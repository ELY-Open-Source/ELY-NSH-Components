//! 1723 InsuranceInfo: generated from compose; renders and answers its checks.

use ely_car::{insurance_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(insurance_info().policy("PX-204-7781").on_call(move || said.set("call".into())))))
}

#[test]
fn insurance_info_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL INSURER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}
