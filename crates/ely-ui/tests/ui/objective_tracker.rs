//! 2078 ObjectiveTracker: generated from compose; renders and answers its checks.

use ely_game::{objective_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(objective_tracker().quest("Gate").steps(vec!["Key".into(), "Door".into()]).on_pin(move |v: &bool| said.set(format!("pin {v}").into())))))
}

#[test]
fn objective_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PIN TO HUD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pin true").unwrap(), "missing {}; on screen: {:?}", "text:said:pin true", app.screen().texts());
}
