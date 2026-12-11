//! 2496 CrowdDensity: generated from compose; renders and answers its checks.

use ely_gov::{crowd_density};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crowd_density().areas(vec!["Gate A".into()]).density(vec![4.6]).limit(4.0).on_act(move || said.set("act".into())))))
}

#[test]
fn crowd_density_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate A$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate A$/i", app.screen().texts());
    app.press("text:OPEN OVERFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act").unwrap(), "missing {}; on screen: {:?}", "text:said:act", app.screen().texts());
}
