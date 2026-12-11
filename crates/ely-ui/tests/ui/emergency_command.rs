//! 2451 EmergencyCommand: generated from compose; renders and answers its checks.

use ely_gov::{emergency_command};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_command().incident("Riverside flood").level(2).figures(vec!["46".into()]).tasks(vec!["Open shelter 3".into()]).lanes(vec![0]))))
}

#[test]
fn emergency_command_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside flood$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside flood$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Open shelter 3$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Open shelter 3$/i", app.screen().texts());
    assert!(app.screen().matches("text:Level II").unwrap(), "missing {}; on screen: {:?}", "text:Level II", app.screen().texts());
}
