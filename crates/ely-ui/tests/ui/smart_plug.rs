//! 1509 SmartPlug: generated from compose; renders and answers its checks.

use ely_home::{smart_plug};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_plug().name("Kettle").watts(1840.0).today(vec![0.0, 1840.0]).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[test]
fn smart_plug_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/kettle/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:power true").unwrap(), "missing {}; on screen: {:?}", "text:said:power true", app.screen().texts());
}
