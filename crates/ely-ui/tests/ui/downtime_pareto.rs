//! 2207 DowntimePareto: generated from compose; renders and answers its checks.

use ely_industry::{downtime_pareto};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(downtime_pareto().reasons(vec!["Changeover".into(), "Jam".into()]).minutes(vec![120.0, 45.0]).stops(9))))
}

#[test]
fn downtime_pareto_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Changeover").unwrap(), "missing {}; on screen: {:?}", "text:Changeover", app.screen().texts());
    assert!(app.screen().matches("text:/165/").unwrap(), "missing {}; on screen: {:?}", "text:/165/", app.screen().texts());
}
