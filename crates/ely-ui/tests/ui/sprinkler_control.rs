//! 1519 SprinklerControl: generated from compose; renders and answers its checks.

use ely_home::{sprinkler_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sprinkler_control().zones(vec!["Front lawn".into()]).minutes(10.0).on_run(move || said.set("run".into())))))
}

#[test]
fn sprinkler_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START WATERING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}
