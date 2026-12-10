//! 1552 ActivityZones: generated from compose; renders and answers its checks.

use ely_home::{activity_zones};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(activity_zones().src("asset:/gallery/assets/panel.png").zone(vec![0.1, 0.2, 0.5, 0.5]).on_sensitivity(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn activity_zones_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 2").unwrap(), "missing {}; on screen: {:?}", "text:said:level 2", app.screen().texts());
}
