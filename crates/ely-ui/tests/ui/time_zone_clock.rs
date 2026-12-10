//! 1833 TimeZoneClock: generated from compose; renders and answers its checks.

use ely_travel::{time_zone_clock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_zone_clock().times(vec![36000, 68400]))))
}

#[test]
fn time_zone_clock_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+9/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+9/", app.screen().texts());
}
