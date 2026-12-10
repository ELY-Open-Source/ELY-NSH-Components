//! 2223 ProductionSchedule: generated from compose; renders and answers its checks.

use ely_industry::{production_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(production_schedule().lines(vec!["Line 1".into()]).days(vec!["Mon".into()]).quantities(vec![vec![480.0]]).week("W 14"))))
}

#[test]
fn production_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/W 14/").unwrap(), "missing {}; on screen: {:?}", "text:/W 14/", app.screen().texts());
    assert!(app.screen().matches("text:/480/").unwrap(), "missing {}; on screen: {:?}", "text:/480/", app.screen().texts());
}
