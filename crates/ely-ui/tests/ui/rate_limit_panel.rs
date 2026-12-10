//! 1223 RateLimitPanel: generated from compose; renders and answers its checks.

use ely_devtools::{rate_limit_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rate_limit_panel().limit(1000).used(820).reset(40).history(vec![10.0, 30.0]).ticks(vec!["1".into(), "2".into()]))))
}

#[test]
fn rate_limit_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:180").unwrap(), "missing {}; on screen: {:?}", "text:180", app.screen().texts());
}
