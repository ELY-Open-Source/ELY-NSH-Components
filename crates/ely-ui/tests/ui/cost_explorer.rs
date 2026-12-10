//! 1247 CostExplorer: generated from compose; renders and answers its checks.

use ely_devtools::{cost_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_explorer().services(vec!["Compute".into(), "Storage".into()]).days(vec!["Mon".into(), "Tue".into()]).costs(vec![vec![10.0, 20.0], vec![5.0, 5.0]]).previous(32.0).currency("$"))))
}

#[test]
fn cost_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$40.00").unwrap(), "missing {}; on screen: {:?}", "text:$40.00", app.screen().texts());
    assert!(app.screen().matches("text:+25.0%").unwrap(), "missing {}; on screen: {:?}", "text:+25.0%", app.screen().texts());
}
