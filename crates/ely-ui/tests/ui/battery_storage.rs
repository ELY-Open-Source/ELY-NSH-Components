//! 1562 BatteryStorage: generated from compose; renders and answers its checks.

use ely_home::{battery_storage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_storage().charge(0.7).power(1.5).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn battery_storage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BACKUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 1", app.screen().texts());
}
