//! 1569 WaterUsage: generated from compose; renders and answers its checks.

use ely_home::{water_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_usage().total(1240.0))))
}

#[test]
fn water_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Water this week/i").unwrap(), "missing {}; on screen: {:?}", "label:/Water this week/i", app.screen().texts());
}
