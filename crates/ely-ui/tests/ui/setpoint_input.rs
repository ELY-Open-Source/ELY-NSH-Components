//! 2192 SetpointInput: generated from compose; renders and answers its checks.

use ely_industry::{setpoint_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(setpoint_input().tag("TIC-201").setpoint(80.0).pv(78.5).min(20.0).max(120.0).unit("°C").on_apply(move |v: &f64| said.set(format!("sp {v}").into())))))
}

#[test]
fn setpoint_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TIC-201").unwrap(), "missing {}; on screen: {:?}", "text:TIC-201", app.screen().texts());
    assert!(app.screen().matches("text:/-1\\.5/").unwrap(), "missing {}; on screen: {:?}", "text:/-1\\.5/", app.screen().texts());
    app.press("text:APPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sp 80").unwrap(), "missing {}; on screen: {:?}", "text:said:sp 80", app.screen().texts());
}
