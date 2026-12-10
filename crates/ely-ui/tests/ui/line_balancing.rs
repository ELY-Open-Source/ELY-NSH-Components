//! 2241 LineBalancing: generated from compose; renders and answers its checks.

use ely_industry::{line_balancing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_balancing().stations(vec!["Weld".into(), "Paint".into()]).loads(vec![50.0, 100.0]).takt(100.0))))
}

#[test]
fn line_balancing_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Line efficiency 75/i").unwrap(), "missing {}; on screen: {:?}", "label:/Line efficiency 75/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Paint$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Paint$/i", app.screen().texts());
}
