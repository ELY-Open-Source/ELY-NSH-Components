//! 1585 DelayAction: generated from compose; renders and answers its checks.

use ely_home::{delay_action};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delay_action().values(vec![0, 5, 30]))))
}

#[test]
fn delay_action_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/330/").unwrap(), "missing {}; on screen: {:?}", "text:/330/", app.screen().texts());
}
