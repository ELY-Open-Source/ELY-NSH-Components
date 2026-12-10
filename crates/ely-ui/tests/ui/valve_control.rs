//! 2188 ValveControl: generated from compose; renders and answers its checks.

use ely_industry::{valve_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(valve_control().tag("XV-301").position(0.0).on_command(move |v: &bool| said.set(format!("open {v}").into()))).child(valve_control().tag("XV-302").position(40.0).locked(true)))))
}

#[test]
fn valve_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^XV\\-301$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^XV\\-301$/i", app.screen().texts());
    app.press("label:/Valve command/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open true").unwrap(), "missing {}; on screen: {:?}", "text:said:open true", app.screen().texts());
    assert!(app.screen().matches("text:INTERLOCKED").unwrap(), "missing {}; on screen: {:?}", "text:INTERLOCKED", app.screen().texts());
}
