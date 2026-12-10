//! 0468 DeviceSessionsList: generated from compose; renders and answers its checks.

use ely_finance::{device_sessions_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sessions_list().devices(vec!["MACBOOK".into()]).details(vec!["NYC · NOW".into()])))
}

#[test]
fn device_sessions_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MACBOOK").unwrap(), "missing {}; on screen: {:?}", "text:MACBOOK", app.screen().texts());
}
