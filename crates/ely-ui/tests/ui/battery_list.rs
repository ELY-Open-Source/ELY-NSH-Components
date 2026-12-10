//! 1603 BatteryList: generated from compose; renders and answers its checks.

use ely_home::{battery_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_list().names(vec!["Door lock".into(), "Hall sensor".into()]).levels(vec![0.8, 0.1]))))
}

#[test]
fn battery_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/hall sensor/i").unwrap(), "missing {}; on screen: {:?}", "text:/hall sensor/i", app.screen().texts());
}
